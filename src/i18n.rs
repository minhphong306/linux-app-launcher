//! UI translations. Vietnamese is the default language.
//!
//! To add a language: add a `Lang` variant, a `Strings` constant, and extend
//! `Lang::ALL`, `Lang::code`, `Lang::from_code` and `Lang::strings`.

use crate::desktop::{Error, ErrorKind};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Lang {
    #[default]
    Vi,
    En,
}

impl Lang {
    pub const ALL: [Lang; 2] = [Lang::Vi, Lang::En];

    pub fn code(self) -> &'static str {
        match self {
            Lang::Vi => "vi",
            Lang::En => "en",
        }
    }

    pub fn from_code(code: &str) -> Option<Lang> {
        match code.trim() {
            "vi" => Some(Lang::Vi),
            "en" => Some(Lang::En),
            _ => None,
        }
    }

    /// Name of the language in that language.
    pub fn native_name(self) -> &'static str {
        match self {
            Lang::Vi => "Tiếng Việt",
            Lang::En => "English",
        }
    }

    pub fn strings(self) -> &'static Strings {
        match self {
            Lang::Vi => &VI,
            Lang::En => &EN,
        }
    }
}

/// Replace `{key}` placeholders in a template.
pub fn fill(template: &str, args: &[(&str, &str)]) -> String {
    let mut s = template.to_string();
    for (k, v) in args {
        s = s.replace(&format!("{{{k}}}"), v);
    }
    s
}

pub struct Strings {
    // menu
    pub menu_app: &'static str,
    pub menu_add_self: &'static str,
    pub menu_quit: &'static str,
    pub menu_settings: &'static str,
    pub menu_language: &'static str,
    pub menu_theme: &'static str,
    pub theme_system: &'static str,
    pub theme_light: &'static str,
    pub theme_dark: &'static str,
    pub menu_help: &'static str,
    pub menu_about: &'static str,
    pub menu_source: &'static str,
    pub menu_report: &'static str,
    // about
    pub about_title: &'static str,
    pub about_version: &'static str,
    pub about_desc: &'static str,
    pub about_author: &'static str,
    pub about_source: &'static str,
    pub about_license: &'static str,
    // header + step 1
    pub subtitle: &'static str,
    pub step1: &'static str,
    pub choose_file: &'static str,
    pub reading: &'static str,
    pub dnd_hint: &'static str,
    pub dialog_pick_appimage: &'static str,
    pub filter_all: &'static str,
    // step 2
    pub step2: &'static str,
    pub change_icon: &'static str,
    pub dialog_pick_icon: &'static str,
    pub filter_images: &'static str,
    pub auto_icon: &'static str,
    pub field_name: &'static str,
    pub field_name_hint: &'static str,
    pub field_comment: &'static str,
    pub field_comment_hint: &'static str,
    pub field_categories: &'static str,
    // step 3
    pub step3: &'static str,
    pub opt_move: &'static str,
    pub opt_move_help: &'static str,
    pub opt_desktop: &'static str,
    pub opt_desktop_help: &'static str,
    pub opt_no_sandbox: &'static str,
    pub opt_no_sandbox_help: &'static str,
    pub opt_terminal: &'static str,
    pub opt_terminal_help: &'static str,
    pub create: &'static str,
    // launcher list
    pub launchers_title: &'static str,
    pub reload: &'static str,
    pub no_launchers: &'static str,
    pub delete: &'static str,
    pub delete_hover: &'static str,
    // status
    pub st_reading: &'static str,
    pub st_read_ok: &'static str,
    pub st_no_icon: &'static str,
    pub st_created: &'static str,
    pub st_desktop_added: &'static str,
    pub st_open_hint: &'static str,
    pub st_self_installed: &'static str,
    pub st_removed: &'static str,
    // errors (detail is appended after ": ")
    pub err_read: &'static str,
    pub err_chmod: &'static str,
    pub err_copy_appimage: &'static str,
    pub err_remove_original: &'static str,
    pub err_empty_name: &'static str,
    pub err_not_found: &'static str,
    pub err_exists: &'static str,
    pub err_copy_icon: &'static str,
    pub err_write_launcher: &'static str,
    pub err_write_shortcut: &'static str,
    pub err_remove_launcher: &'static str,
    pub err_io: &'static str,
}

impl Strings {
    pub fn error(&self, e: &Error) -> String {
        let head = match e.kind {
            ErrorKind::Read => self.err_read,
            ErrorKind::Chmod => self.err_chmod,
            ErrorKind::CopyAppImage => self.err_copy_appimage,
            ErrorKind::RemoveOriginal => self.err_remove_original,
            ErrorKind::EmptyName => self.err_empty_name,
            ErrorKind::NotFound => self.err_not_found,
            ErrorKind::AlreadyExists => self.err_exists,
            ErrorKind::CopyIcon => self.err_copy_icon,
            ErrorKind::WriteLauncher => self.err_write_launcher,
            ErrorKind::WriteShortcut => self.err_write_shortcut,
            ErrorKind::RemoveLauncher => self.err_remove_launcher,
            ErrorKind::Io => self.err_io,
        };
        if e.detail.is_empty() {
            head.to_string()
        } else {
            format!("{head}: {}", e.detail)
        }
    }
}

pub const VI: Strings = Strings {
    menu_app: "Ứng dụng",
    menu_add_self: "Thêm Linux App Launcher vào menu ứng dụng",
    menu_quit: "Thoát",
    menu_settings: "Cài đặt",
    menu_language: "Ngôn ngữ",
    menu_theme: "Giao diện",
    theme_system: "Theo hệ thống",
    theme_light: "Sáng",
    theme_dark: "Tối",
    menu_help: "Trợ giúp",
    menu_about: "Về tác giả…",
    menu_source: "Mã nguồn trên GitHub",
    menu_report: "Báo lỗi / Góp ý",

    about_title: "Giới thiệu",
    about_version: "Phiên bản {version}",
    about_desc: "Tạo launcher (.desktop) cho file AppImage trên Linux.",
    about_author: "Tác giả",
    about_source: "Mã nguồn",
    about_license: "Giấy phép",

    subtitle: "Đưa file AppImage vào menu ứng dụng và Desktop chỉ với vài cú click",
    step1: "Chọn file AppImage",
    choose_file: "Chọn file…",
    reading: "Đang đọc…",
    dnd_hint: "hoặc kéo-thả file .AppImage vào cửa sổ",
    dialog_pick_appimage: "Chọn file AppImage",
    filter_all: "Tất cả",

    step2: "Thông tin ứng dụng",
    change_icon: "Đổi icon",
    dialog_pick_icon: "Chọn icon",
    filter_images: "Ảnh",
    auto_icon: "Icon tự tạo",
    field_name: "Tên ứng dụng",
    field_name_hint: "VD: Orca",
    field_comment: "Mô tả",
    field_comment_hint: "Không bắt buộc",
    field_categories: "Nhóm (Categories)",

    step3: "Tuỳ chọn",
    opt_move: "Chuyển AppImage vào ~/Applications",
    opt_move_help: "Tránh lỡ tay xoá mất file khi dọn thư mục Downloads.",
    opt_desktop: "Tạo shortcut trên Desktop",
    opt_desktop_help: "Ngoài menu ứng dụng, thêm một biểu tượng ra màn hình nền.",
    opt_no_sandbox: "Chạy với --no-sandbox",
    opt_no_sandbox_help:
        "Cần cho app Electron (VS Code, Bruno, Orca…) nếu bấm vào mà không mở được trên Ubuntu 24.04+.",
    opt_terminal: "Chạy trong terminal",
    opt_terminal_help: "Chỉ dùng cho công cụ dòng lệnh.",
    create: "Tạo launcher",

    launchers_title: "Launcher đã tạo  ·  {count}",
    reload: "Tải lại",
    no_launchers: "Chưa có launcher nào.",
    delete: "Xoá",
    delete_hover: "Xoá launcher (giữ lại file AppImage)",

    st_reading: "Đang đọc thông tin và icon từ AppImage…",
    st_read_ok: "Đã lấy được tên và icon. Kiểm tra lại rồi bấm Tạo launcher.",
    st_no_icon:
        "AppImage không có icon — sẽ dùng icon chữ cái đầu. Có thể bấm Đổi icon để chọn ảnh khác.",
    st_created: "Đã tạo launcher cho \"{name}\".\n{path}",
    st_desktop_added: "Đã thêm shortcut trên Desktop.",
    st_open_hint: "Bấm phím Super và gõ tên ứng dụng để mở.",
    st_self_installed: "Đã thêm Linux App Launcher vào menu ứng dụng.\n{path}",
    st_removed: "Đã xoá launcher \"{name}\". File AppImage vẫn được giữ nguyên.",

    err_read: "Không đọc được file",
    err_chmod: "Không cấp được quyền chạy (chmod +x)",
    err_copy_appimage: "Không copy được AppImage",
    err_remove_original: "Đã copy nhưng không xoá được file gốc",
    err_empty_name: "Tên ứng dụng không được để trống",
    err_not_found: "Không tìm thấy file",
    err_exists: "File đã tồn tại",
    err_copy_icon: "Không copy được icon",
    err_write_launcher: "Không ghi được file .desktop",
    err_write_shortcut: "Không ghi được shortcut lên Desktop",
    err_remove_launcher: "Không xoá được launcher",
    err_io: "Lỗi đọc/ghi file",
};

pub const EN: Strings = Strings {
    menu_app: "App",
    menu_add_self: "Add Linux App Launcher to the application menu",
    menu_quit: "Quit",
    menu_settings: "Settings",
    menu_language: "Language",
    menu_theme: "Theme",
    theme_system: "Follow system",
    theme_light: "Light",
    theme_dark: "Dark",
    menu_help: "Help",
    menu_about: "About…",
    menu_source: "Source code on GitHub",
    menu_report: "Report a bug / Feedback",

    about_title: "About",
    about_version: "Version {version}",
    about_desc: "Create desktop launchers (.desktop) for AppImage files on Linux.",
    about_author: "Author",
    about_source: "Source",
    about_license: "License",

    subtitle: "Put any AppImage in your app menu and on your Desktop in a few clicks",
    step1: "Choose an AppImage",
    choose_file: "Choose file…",
    reading: "Reading…",
    dnd_hint: "or drop an .AppImage file onto the window",
    dialog_pick_appimage: "Choose an AppImage",
    filter_all: "All files",

    step2: "App details",
    change_icon: "Change icon",
    dialog_pick_icon: "Choose an icon",
    filter_images: "Images",
    auto_icon: "Generated icon",
    field_name: "App name",
    field_name_hint: "e.g. Orca",
    field_comment: "Description",
    field_comment_hint: "Optional",
    field_categories: "Categories",

    step3: "Options",
    opt_move: "Move the AppImage to ~/Applications",
    opt_move_help: "So it doesn't get deleted by accident when you clean up Downloads.",
    opt_desktop: "Create a Desktop shortcut",
    opt_desktop_help: "Besides the app menu, also put an icon on your Desktop.",
    opt_no_sandbox: "Run with --no-sandbox",
    opt_no_sandbox_help:
        "Needed by Electron apps (VS Code, Bruno, Orca…) that won't start on Ubuntu 24.04+.",
    opt_terminal: "Run in a terminal",
    opt_terminal_help: "Only for command-line tools.",
    create: "Create launcher",

    launchers_title: "Your launchers  ·  {count}",
    reload: "Reload",
    no_launchers: "No launchers yet.",
    delete: "Remove",
    delete_hover: "Remove the launcher (the AppImage is kept)",

    st_reading: "Reading details and icon from the AppImage…",
    st_read_ok: "Got the name and icon. Review them, then click Create launcher.",
    st_no_icon:
        "This AppImage has no icon — an initials icon will be used. Click Change icon to pick an image instead.",
    st_created: "Created a launcher for \"{name}\".\n{path}",
    st_desktop_added: "Added a shortcut to your Desktop.",
    st_open_hint: "Press the Super key and type the app's name to open it.",
    st_self_installed: "Added Linux App Launcher to the application menu.\n{path}",
    st_removed: "Removed the launcher for \"{name}\". The AppImage was kept.",

    err_read: "Couldn't read the file",
    err_chmod: "Couldn't make the file executable (chmod +x)",
    err_copy_appimage: "Couldn't copy the AppImage",
    err_remove_original: "Copied, but couldn't remove the original file",
    err_empty_name: "The app name can't be empty",
    err_not_found: "File not found",
    err_exists: "File already exists",
    err_copy_icon: "Couldn't copy the icon",
    err_write_launcher: "Couldn't write the .desktop file",
    err_write_shortcut: "Couldn't write the Desktop shortcut",
    err_remove_launcher: "Couldn't remove the launcher",
    err_io: "File read/write error",
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codes_round_trip() {
        for l in Lang::ALL {
            assert_eq!(Lang::from_code(l.code()), Some(l));
        }
        assert_eq!(Lang::default(), Lang::Vi);
    }

    #[test]
    fn fill_replaces_placeholders() {
        assert_eq!(
            fill("A {name} B {n}", &[("name", "x"), ("n", "2")]),
            "A x B 2"
        );
    }

    #[test]
    fn templates_keep_their_placeholders() {
        for l in Lang::ALL {
            let s = l.strings();
            assert!(s.st_created.contains("{name}") && s.st_created.contains("{path}"));
            assert!(s.launchers_title.contains("{count}"));
            assert!(s.about_version.contains("{version}"));
            assert!(s.st_removed.contains("{name}"));
            assert!(s.st_self_installed.contains("{path}"));
        }
    }
}
