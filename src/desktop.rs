//! Core logic: inspect an AppImage, write/remove `.desktop` launchers.
//!
//! Spec refs:
//! - Desktop Entry: https://specifications.freedesktop.org/desktop-entry-spec/latest/
//! - AppImage runtime supports `--appimage-extract <pattern>` (no FUSE needed).

use std::fs;
use std::io::Read;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

/// Key written into every launcher we create, so we can list/remove them later.
pub const MARKER: &str = "X-Linux-App-Launcher";
/// Marker written by versions before the rename; still recognised.
const LEGACY_MARKER: &str = "X-AppImage-Launcher";

// ---------------------------------------------------------------- errors

/// What went wrong; the UI turns this into a translated message (see `i18n`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ErrorKind {
    Read,
    Chmod,
    CopyAppImage,
    RemoveOriginal,
    EmptyName,
    NotFound,
    AlreadyExists,
    CopyIcon,
    WriteLauncher,
    WriteShortcut,
    RemoveLauncher,
    Io,
}

#[derive(Clone, Debug)]
pub struct Error {
    pub kind: ErrorKind,
    /// Path and/or OS error text, shown after the translated message.
    pub detail: String,
}

impl Error {
    fn new(kind: ErrorKind, detail: impl std::fmt::Display) -> Self {
        Self {
            kind,
            detail: detail.to_string(),
        }
    }
}

fn io(e: std::io::Error) -> Error {
    Error::new(ErrorKind::Io, e)
}

fn at(kind: ErrorKind, p: &Path) -> impl FnOnce(std::io::Error) -> Error + '_ {
    move |e| Error::new(kind, format!("{} ({e})", p.display()))
}

// ---------------------------------------------------------------- paths

pub fn home() -> PathBuf {
    PathBuf::from(std::env::var("HOME").unwrap_or_else(|_| "/tmp".into()))
}

fn data_home() -> PathBuf {
    std::env::var("XDG_DATA_HOME")
        .ok()
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| home().join(".local/share"))
}

pub fn applications_dir() -> PathBuf {
    data_home().join("applications")
}

fn icons_dir() -> PathBuf {
    data_home().join("icons/linux-app-launcher")
}

pub fn appimages_dir() -> PathBuf {
    home().join("Applications")
}

/// Localized desktop folder (e.g. "Màn hình nền"), via xdg-user-dir.
pub fn desktop_dir() -> PathBuf {
    Command::new("xdg-user-dir")
        .arg("DESKTOP")
        .output()
        .ok()
        .and_then(|o| String::from_utf8(o.stdout).ok())
        .map(|s| PathBuf::from(s.trim()))
        .filter(|p| !p.as_os_str().is_empty() && p != &home())
        .unwrap_or_else(|| home().join("Desktop"))
}

// ---------------------------------------------------------------- helpers

fn make_executable(p: &Path) -> Result<(), Error> {
    let mut perm = fs::metadata(p)
        .map_err(at(ErrorKind::Read, p))?
        .permissions();
    perm.set_mode(perm.mode() | 0o755);
    fs::set_permissions(p, perm).map_err(at(ErrorKind::Chmod, p))
}

/// Lowercase ASCII slug used for file names: "GIMP 3.2" -> "gimp-3-2".
pub fn slug(name: &str) -> String {
    let mut out = String::new();
    for c in name.chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c.to_ascii_lowercase());
        } else if !out.ends_with('-') && !out.is_empty() {
            out.push('-');
        }
    }
    let out = out.trim_end_matches('-').to_string();
    if out.is_empty() {
        "appimage".into()
    } else {
        out
    }
}

/// Guess a readable name from the file name: "bruno_4.1.0_x86_64_linux.AppImage" -> "Bruno".
pub fn guess_name(p: &Path) -> String {
    let stem = p.file_stem().and_then(|s| s.to_str()).unwrap_or("App");
    let first = stem
        .split(['_', '-', '.', ' '])
        .find(|s| !s.is_empty())
        .unwrap_or(stem);
    let mut cs = first.chars();
    match cs.next() {
        Some(c) => c.to_uppercase().collect::<String>() + cs.as_str(),
        None => "App".into(),
    }
}

/// Quote one argument for the Exec= key (spec: reserved chars inside double quotes).
fn exec_quote(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' | '`' | '$' | '\\' => {
                out.push('\\');
                out.push(c);
            }
            '%' => out.push_str("%%"),
            _ => out.push(c),
        }
    }
    out.push('"');
    out
}

/// Escape a string value (Name=, Comment=...) — no newlines allowed.
fn value(s: &str) -> String {
    s.trim()
        .replace('\\', "\\\\")
        .replace('\n', " ")
        .replace('\r', "")
}

fn unique_tmp_dir(tag: &str) -> PathBuf {
    let n = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    std::env::temp_dir().join(format!(
        "linux-app-launcher-{tag}-{}-{n}",
        std::process::id()
    ))
}

/// Run `<appimage> --appimage-extract <pattern>` inside `dir`, killed after a timeout
/// (guards against legacy type-1 AppImages that would just start the app instead).
fn extract(appimage: &Path, pattern: &str, dir: &Path) -> bool {
    let child = Command::new(appimage)
        .arg("--appimage-extract")
        .arg(pattern)
        .current_dir(dir)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();
    let Ok(mut child) = child else { return false };
    let start = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(st)) => return st.success(),
            Ok(None) if start.elapsed() > Duration::from_secs(15) => {
                let _ = child.kill();
                let _ = child.wait();
                return false;
            }
            Ok(None) => std::thread::sleep(Duration::from_millis(50)),
            Err(_) => return false,
        }
    }
}

fn icon_ext(p: &Path) -> &'static str {
    let mut buf = [0u8; 512];
    let n = fs::File::open(p)
        .and_then(|mut f| f.read(&mut buf))
        .unwrap_or(0);
    let head = &buf[..n];
    if head.starts_with(b"\x89PNG") {
        "png"
    } else if String::from_utf8_lossy(head).contains("<svg") || head.starts_with(b"<?xml") {
        "svg"
    } else if p.extension().and_then(|e| e.to_str()) == Some("xpm") {
        "xpm"
    } else {
        "png"
    }
}

// ---------------------------------------------------------------- inspect

#[derive(Default, Clone, Debug)]
pub struct Metadata {
    pub name: Option<String>,
    pub comment: Option<String>,
    pub categories: Option<String>,
    /// Icon copied out to a temp file (kept until the launcher is created).
    pub icon: Option<PathBuf>,
}

fn parse_desktop_entry(text: &str) -> Metadata {
    let mut m = Metadata::default();
    let mut in_entry = false;
    for line in text.lines() {
        let line = line.trim();
        if line.starts_with('[') {
            in_entry = line == "[Desktop Entry]";
            continue;
        }
        if !in_entry {
            continue;
        }
        if let Some((k, v)) = line.split_once('=') {
            let v = v.trim().to_string();
            match k.trim() {
                "Name" => m.name = Some(v),
                "Comment" => m.comment = Some(v),
                "Categories" => m.categories = Some(v),
                _ => {}
            }
        }
    }
    m
}

fn icon_key(text: &str) -> Option<String> {
    text.lines()
        .map(str::trim)
        .find_map(|l| l.strip_prefix("Icon=").map(|s| s.trim().to_string()))
}

/// Read name / comment / categories / icon out of the AppImage without running the app.
pub fn inspect(appimage: &Path) -> Result<Metadata, Error> {
    make_executable(appimage)?;
    let tmp = unique_tmp_dir("inspect");
    fs::create_dir_all(&tmp).map_err(io)?;
    let root = tmp.join("squashfs-root");

    let result = {
        let mut meta = Metadata::default();
        let mut icon_name = None;

        // Files at the AppImage root are often symlinks (possibly chained) into usr/share/…
        let resolve = |start: PathBuf| -> Option<PathBuf> {
            let mut rel = start;
            for _ in 0..6 {
                extract(appimage, &rel.to_string_lossy(), &tmp);
                let p = root.join(&rel);
                match fs::symlink_metadata(&p) {
                    Ok(md) if md.file_type().is_symlink() => {
                        let target = fs::read_link(&p).ok()?;
                        let parent = rel.parent().map(Path::to_path_buf).unwrap_or_default();
                        rel = if target.is_absolute() {
                            target.strip_prefix("/").unwrap_or(&target).to_path_buf()
                        } else {
                            parent.join(target)
                        };
                    }
                    Ok(md) if md.is_file() && md.len() > 0 => return Some(p),
                    _ => return None,
                }
            }
            None
        };

        if extract(appimage, "*.desktop", &tmp) {
            let names: Vec<PathBuf> = fs::read_dir(&root)
                .map(|rd| {
                    rd.flatten()
                        .map(|e| PathBuf::from(e.file_name()))
                        .filter(|p| p.extension().and_then(|x| x.to_str()) == Some("desktop"))
                        .collect()
                })
                .unwrap_or_default();
            for name in names {
                if let Some(text) = resolve(name).and_then(|p| fs::read_to_string(p).ok()) {
                    meta = parse_desktop_entry(&text);
                    icon_name = icon_key(&text);
                    break;
                }
            }
        }

        let mut found = resolve(PathBuf::from(".DirIcon"));
        // Fallback: <Icon>.png / <Icon>.svg at the AppImage root.
        if found.is_none() {
            if let Some(name) = &icon_name {
                for ext in ["png", "svg", "xpm"] {
                    let f = format!("{name}.{ext}");
                    extract(appimage, &f, &tmp);
                    let p = root.join(&f);
                    if p.is_file() {
                        found = Some(p);
                        break;
                    }
                }
            }
        }
        if let Some(p) = found {
            let dest = unique_tmp_dir("icon").with_extension(icon_ext(&p));
            if fs::copy(&p, &dest).is_ok() {
                meta.icon = Some(dest);
            }
        }
        Ok(meta)
    };

    let _ = fs::remove_dir_all(&tmp);
    result
}

// ---------------------------------------------------------------- create

#[derive(Clone, Debug)]
pub struct Options {
    pub appimage: PathBuf,
    pub name: String,
    pub comment: String,
    pub categories: String,
    pub icon: Option<PathBuf>,
    pub terminal: bool,
    pub no_sandbox: bool,
    pub move_to_apps: bool,
    pub on_desktop: bool,
}

pub struct Created {
    pub desktop_file: PathBuf,
    pub appimage: PathBuf,
    pub desktop_copy: Option<PathBuf>,
}

fn move_file(from: &Path, to: &Path) -> Result<(), Error> {
    if fs::rename(from, to).is_ok() {
        return Ok(());
    }
    // Cross-filesystem: copy then delete.
    fs::copy(from, to).map_err(|e| Error::new(ErrorKind::CopyAppImage, e))?;
    fs::remove_file(from).map_err(|e| Error::new(ErrorKind::RemoveOriginal, e))
}

pub fn create(o: &Options) -> Result<Created, Error> {
    if o.name.trim().is_empty() {
        return Err(Error::new(ErrorKind::EmptyName, ""));
    }
    if !o.appimage.is_file() {
        return Err(Error::new(ErrorKind::NotFound, o.appimage.display()));
    }
    let id = slug(&o.name);

    // 1. Where the AppImage will live.
    let mut appimage = fs::canonicalize(&o.appimage).map_err(io)?;
    // A symlink is left alone: moving it would move whatever file it points to.
    let is_link = fs::symlink_metadata(&o.appimage)
        .map(|m| m.file_type().is_symlink())
        .unwrap_or(false);
    if o.move_to_apps && !is_link {
        let dir = appimages_dir();
        fs::create_dir_all(&dir).map_err(io)?;
        let target = dir.join(appimage.file_name().unwrap());
        if target != appimage {
            if target.exists() {
                return Err(Error::new(ErrorKind::AlreadyExists, target.display()));
            }
            move_file(&appimage, &target)?;
            appimage = target;
        }
    }
    make_executable(&appimage)?;

    // 2. Icon -> ~/.local/share/icons/linux-app-launcher/<id>.<ext>
    //    No icon? Generate one from the app's initials.
    let dir = icons_dir();
    fs::create_dir_all(&dir).map_err(io)?;
    let icon_value = match &o.icon {
        Some(src) if src.is_file() => {
            let dest = dir.join(format!("{id}.{}", icon_ext(src)));
            fs::copy(src, &dest).map_err(|e| Error::new(ErrorKind::CopyIcon, e))?;
            dest.to_string_lossy().into_owned()
        }
        _ => crate::fonts::bold()
            .and_then(|font| crate::letter_icon::render(&o.name, 256, &font))
            .and_then(|img| {
                let dest = dir.join(format!("{id}.png"));
                img.save(&dest)
                    .ok()
                    .map(|_| dest.to_string_lossy().into_owned())
            })
            .unwrap_or_else(|| "application-x-executable".into()),
    };

    // 3. The .desktop file.
    let mut exec = exec_quote(&appimage.to_string_lossy());
    if o.no_sandbox {
        exec.push_str(" --no-sandbox");
    }
    exec.push_str(" %U");
    let categories = {
        let c = value(&o.categories);
        if c.is_empty() {
            "Utility;".to_string()
        } else if c.ends_with(';') {
            c
        } else {
            c + ";"
        }
    };
    let mut content = String::from("[Desktop Entry]\nType=Application\nVersion=1.0\n");
    content += &format!("Name={}\n", value(&o.name));
    if !o.comment.trim().is_empty() {
        content += &format!("Comment={}\n", value(&o.comment));
    }
    content += &format!("Exec={exec}\n");
    content += &format!("TryExec={}\n", appimage.to_string_lossy());
    content += &format!("Icon={icon_value}\n");
    content += &format!("Terminal={}\n", o.terminal);
    content += &format!("Categories={categories}\n");
    content += &format!("StartupWMClass={}\n", value(&o.name));
    content += &format!("{MARKER}=true\n");

    let apps = applications_dir();
    fs::create_dir_all(&apps).map_err(io)?;
    let desktop_file = apps.join(format!("appimage-{id}.desktop"));
    fs::write(&desktop_file, &content).map_err(at(ErrorKind::WriteLauncher, &desktop_file))?;
    make_executable(&desktop_file)?;

    // 4. Optional shortcut on the Desktop (GNOME needs it marked trusted).
    let desktop_copy = if o.on_desktop {
        let dir = desktop_dir();
        fs::create_dir_all(&dir).map_err(io)?;
        let p = dir.join(format!("appimage-{id}.desktop"));
        fs::write(&p, &content).map_err(at(ErrorKind::WriteShortcut, &p))?;
        make_executable(&p)?;
        let _ = Command::new("gio")
            .args(["set", &p.to_string_lossy(), "metadata::trusted", "true"])
            .status();
        Some(p)
    } else {
        None
    };

    let _ = Command::new("update-desktop-database").arg(&apps).status();

    Ok(Created {
        desktop_file,
        appimage,
        desktop_copy,
    })
}

/// Add Linux App Launcher itself to the app menu, pointing at the running binary.
/// Also registers it as an "Open with…" handler for AppImage files.
pub fn install_self() -> Result<PathBuf, Error> {
    let exe = std::env::current_exe().map_err(io)?;
    let content = format!(
        "[Desktop Entry]\nType=Application\nVersion=1.0\nName=Linux App Launcher\n\
         Comment=Create desktop launchers for AppImage files\nComment[vi]=Tạo launcher cho file AppImage\n\
         Exec={} %f\nTryExec={}\nIcon=linux-app-launcher\nTerminal=false\nCategories=Utility;\n\
         MimeType=application/vnd.appimage;application/x-iso9660-appimage;\n\
         StartupWMClass=linux-app-launcher\n",
        exec_quote(&exe.to_string_lossy()),
        exe.to_string_lossy()
    );
    let apps = applications_dir();
    fs::create_dir_all(&apps).map_err(io)?;
    let file = apps.join("linux-app-launcher.desktop");
    fs::write(&file, &content).map_err(io)?;
    make_executable(&file)?;
    // Keep an existing Desktop shortcut in sync.
    let copy = desktop_dir().join("linux-app-launcher.desktop");
    if copy.is_file() {
        let _ = fs::write(&copy, &content);
    }
    let _ = Command::new("update-desktop-database").arg(&apps).status();
    Ok(file)
}

// ---------------------------------------------------------------- list / remove

#[derive(Clone, Debug)]
pub struct Managed {
    pub name: String,
    pub file: PathBuf,
    pub appimage: String,
    /// Icon file, when Icon= is an existing absolute path (theme names give None).
    pub icon: Option<PathBuf>,
}

pub fn list_managed() -> Vec<Managed> {
    let mut out = Vec::new();
    let Ok(rd) = fs::read_dir(applications_dir()) else {
        return out;
    };
    for e in rd.flatten() {
        let p = e.path();
        if p.extension().and_then(|x| x.to_str()) != Some("desktop") {
            continue;
        }
        let Ok(text) = fs::read_to_string(&p) else {
            continue;
        };
        let marked = |m: &str| text.lines().any(|l| l.trim() == format!("{m}=true"));
        if !marked(MARKER) && !marked(LEGACY_MARKER) {
            continue;
        }
        let get = |k: &str| {
            text.lines()
                .find_map(|l| l.strip_prefix(&format!("{k}=")).map(str::to_string))
                .unwrap_or_default()
        };
        let icon = Some(PathBuf::from(get("Icon"))).filter(|p| p.is_absolute() && p.is_file());
        out.push(Managed {
            name: get("Name"),
            file: p.clone(),
            appimage: get("TryExec"),
            icon,
        });
    }
    out.sort_by_key(|a| a.name.to_lowercase());
    out
}

/// Remove the launcher, its icon and Desktop copy. The AppImage itself is kept.
pub fn remove(m: &Managed) -> Result<(), Error> {
    let text = fs::read_to_string(&m.file).unwrap_or_default();
    if let Some(icon) = icon_key(&text) {
        let p = PathBuf::from(&icon);
        if p.starts_with(icons_dir()) {
            let _ = fs::remove_file(p);
        }
    }
    if let Some(fname) = m.file.file_name() {
        let copy = desktop_dir().join(fname);
        if copy.is_file() {
            let _ = fs::remove_file(copy);
        }
    }
    fs::remove_file(&m.file).map_err(at(ErrorKind::RemoveLauncher, &m.file))?;
    let _ = Command::new("update-desktop-database")
        .arg(applications_dir())
        .status();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slug_works() {
        assert_eq!(slug("GIMP 3.2"), "gimp-3-2");
        assert_eq!(slug("  !!  "), "appimage");
    }

    #[test]
    fn guess_name_works() {
        assert_eq!(
            guess_name(Path::new("/x/bruno_4.1.0_x86_64_linux.AppImage")),
            "Bruno"
        );
        assert_eq!(guess_name(Path::new("GIMP-3.2.4-x86_64.AppImage")), "GIMP");
    }

    #[test]
    fn exec_quote_escapes() {
        assert_eq!(exec_quote("/a b/$x%"), "\"/a b/\\$x%%\"");
    }

    /// `APPIMAGE=/path/x.AppImage cargo test inspect_real -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn inspect_real() {
        let p = PathBuf::from(std::env::var("APPIMAGE").expect("set APPIMAGE"));
        let m = inspect(&p).unwrap();
        println!("{m:?}");
        assert!(m.icon.is_some());
    }

    #[test]
    fn parses_entry() {
        let m =
            parse_desktop_entry("[Desktop Entry]\nName=Foo\nCategories=Dev;\n[Other]\nName=Bar\n");
        assert_eq!(m.name.as_deref(), Some("Foo"));
        assert_eq!(m.categories.as_deref(), Some("Dev;"));
    }
}
