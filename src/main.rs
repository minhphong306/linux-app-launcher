mod desktop;
mod fonts;
mod i18n;
mod letter_icon;
mod settings;

use desktop::{Managed, Metadata, Options};
use eframe::egui::{
    self, vec2, Color32, FontData, FontDefinitions, FontFamily, FontId, Margin, RichText, Rounding,
    Stroke, TextStyle,
};
use i18n::{fill, Lang, Strings};
use settings::{Settings, Theme};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver};

const APP_NAME: &str = "Linux App Launcher";
const APP_ID: &str = "linux-app-launcher";
const ACCENT: Color32 = Color32::from_rgb(53, 132, 228); // GNOME blue
const GREEN: Color32 = Color32::from_rgb(46, 160, 90);
const RED: Color32 = Color32::from_rgb(224, 72, 72);

const AUTHOR: &str = "Phong Do";
const AUTHOR_GITHUB: &str = "minhphong306";
const AUTHOR_EMAIL: &str = "dominhphong306@gmail.com";
const REPO_URL: &str = env!("CARGO_PKG_REPOSITORY");

/// App icon at the sizes GNOME looks up, embedded in the binary.
const ICONS: [(u32, &[u8]); 5] = [
    (48, include_bytes!("../assets/icon-48.png")),
    (64, include_bytes!("../assets/icon-64.png")),
    (128, include_bytes!("../assets/icon-128.png")),
    (256, include_bytes!("../assets/icon-256.png")),
    (512, include_bytes!("../assets/icon-512.png")),
];

/// Install our icon into ~/.local/share/icons/hicolor so `Icon=linux-app-launcher`
/// in the launcher (and the dock / app grid) resolve to it.
fn install_own_icon() {
    let base = desktop::home().join(".local/share/icons/hicolor");
    for (size, bytes) in ICONS {
        let dir = base.join(format!("{size}x{size}/apps"));
        let path = dir.join(format!("{APP_ID}.png"));
        if std::fs::read(&path).ok().as_deref() != Some(bytes) {
            let _ = std::fs::create_dir_all(&dir);
            let _ = std::fs::write(&path, bytes);
        }
    }
    let scalable = base.join("scalable/apps");
    let _ = std::fs::create_dir_all(&scalable);
    let _ = std::fs::write(
        scalable.join(format!("{APP_ID}.svg")),
        include_bytes!("../assets/icon.svg"),
    );
}

fn main() -> eframe::Result<()> {
    install_own_icon();
    // `linux-app-launcher [file.AppImage]` opens with that file pre-selected
    // ("Open with…" from the file manager).
    let initial = std::env::args_os()
        .nth(1)
        .map(PathBuf::from)
        .filter(|p| p.is_file());
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title(APP_NAME)
            .with_inner_size([760.0, 860.0])
            .with_min_inner_size([560.0, 520.0])
            .with_app_id(APP_ID)
            .with_icon(
                eframe::icon_data::from_png_bytes(include_bytes!("../assets/icon-256.png"))
                    .expect("valid icon"),
            ),
        ..Default::default()
    };
    eframe::run_native(
        APP_NAME,
        options,
        Box::new(|cc| {
            egui_extras::install_image_loaders(&cc.egui_ctx);
            setup_fonts(&cc.egui_ctx);
            setup_style(&cc.egui_ctx);
            let settings = Settings::load();
            apply_theme(&cc.egui_ctx, settings.theme);
            Ok(Box::new(App::new(initial, settings)))
        }),
    )
}

// ---------------------------------------------------------------- look & feel

/// egui's built-in font lacks most Vietnamese precomposed glyphs (ạ, ế, ữ…),
/// so put a full system font (Noto Sans / DejaVu) in front of it.
fn setup_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    let regular = fonts::regular();
    let bold = fonts::bold();

    if let Some(r) = regular {
        fonts.font_data.insert("ui".into(), FontData::from_owned(r));
        fonts
            .families
            .get_mut(&FontFamily::Proportional)
            .unwrap()
            .insert(0, "ui".into());
        // Hack (monospace) has no Vietnamese either: fall back to the UI font.
        fonts
            .families
            .get_mut(&FontFamily::Monospace)
            .unwrap()
            .push("ui".into());
    }
    let mut bold_family = fonts.families[&FontFamily::Proportional].clone();
    if let Some(b) = bold {
        fonts
            .font_data
            .insert("ui-bold".into(), FontData::from_owned(b));
        bold_family.insert(0, "ui-bold".into());
    }
    fonts
        .families
        .insert(FontFamily::Name("bold".into()), bold_family);
    ctx.set_fonts(fonts);
}

fn setup_style(ctx: &egui::Context) {
    ctx.all_styles_mut(|s| {
        s.text_styles = [
            (
                TextStyle::Heading,
                FontId::new(30.0, FontFamily::Name("bold".into())),
            ),
            (TextStyle::Body, FontId::new(17.0, FontFamily::Proportional)),
            (
                TextStyle::Button,
                FontId::new(17.0, FontFamily::Proportional),
            ),
            (
                TextStyle::Small,
                FontId::new(14.5, FontFamily::Proportional),
            ),
            (
                TextStyle::Monospace,
                FontId::new(15.0, FontFamily::Monospace),
            ),
        ]
        .into();
        s.spacing.item_spacing = vec2(10.0, 10.0);
        s.spacing.button_padding = vec2(14.0, 7.0);
        s.spacing.interact_size.y = 34.0;
        s.spacing.icon_width = 20.0;
        s.spacing.icon_width_inner = 12.0;
        let r = Rounding::same(8.0);
        let w = &mut s.visuals.widgets;
        for wv in [
            &mut w.noninteractive,
            &mut w.inactive,
            &mut w.hovered,
            &mut w.active,
            &mut w.open,
        ] {
            wv.rounding = r;
        }
        s.visuals.selection.bg_fill = ACCENT;
        s.visuals.selection.stroke = Stroke::new(1.5_f32, Color32::WHITE);
        s.visuals.hyperlink_color = ACCENT;
    });
    // Light theme: inputs need their own fill and a border to stand out on white cards.
    ctx.style_mut_of(egui::Theme::Light, |s| {
        s.visuals.extreme_bg_color = Color32::from_gray(244);
        s.visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, Color32::from_gray(210));
        s.visuals.widgets.inactive.weak_bg_fill = Color32::from_gray(236);
        s.visuals.widgets.inactive.bg_fill = Color32::from_gray(236);
    });
}

fn apply_theme(ctx: &egui::Context, theme: Theme) {
    ctx.set_theme(match theme {
        Theme::System => egui::ThemePreference::System,
        Theme::Light => egui::ThemePreference::Light,
        Theme::Dark => egui::ThemePreference::Dark,
    });
}

fn bold(text: impl Into<String>, size: f32) -> RichText {
    RichText::new(text)
        .family(FontFamily::Name("bold".into()))
        .size(size)
        .strong()
}

/// A rounded "card" with a numbered title.
fn card<R>(ui: &mut egui::Ui, step: &str, title: &str, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    let v = ui.visuals();
    let fill = if v.dark_mode {
        Color32::from_gray(38)
    } else {
        Color32::WHITE
    };
    let stroke = Stroke::new(
        1.0_f32,
        if v.dark_mode {
            Color32::from_gray(55)
        } else {
            Color32::from_gray(222)
        },
    );
    egui::Frame::none()
        .fill(fill)
        .stroke(stroke)
        .rounding(Rounding::same(14.0))
        .inner_margin(Margin::same(20.0))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            if title.is_empty() {
                return add(ui);
            }
            ui.horizontal(|ui| {
                if !step.is_empty() {
                    let (rect, _) = ui.allocate_exact_size(vec2(28.0, 28.0), egui::Sense::hover());
                    ui.painter().circle_filled(rect.center(), 14.0, ACCENT);
                    ui.painter().text(
                        rect.center(),
                        egui::Align2::CENTER_CENTER,
                        step,
                        FontId::new(15.0, FontFamily::Name("bold".into())),
                        Color32::WHITE,
                    );
                }
                ui.label(bold(title, 19.0));
            });
            ui.add_space(6.0);
            add(ui)
        })
        .inner
}

/// Show paths under $HOME as `~/…`.
fn tilde(p: &Path) -> String {
    match p.strip_prefix(desktop::home()) {
        Ok(rest) => format!("~/{}", rest.display()),
        Err(_) => p.display().to_string(),
    }
}

fn icon_image(path: &Path, size: f32) -> egui::Image<'static> {
    egui::Image::new(format!("file://{}", path.display())).fit_to_exact_size(vec2(size, size))
}

/// Grey rounded square shown when there is no icon.
fn icon_placeholder(ui: &mut egui::Ui, size: f32) {
    let (rect, _) = ui.allocate_exact_size(vec2(size, size), egui::Sense::hover());
    let fill = if ui.visuals().dark_mode {
        Color32::from_gray(60)
    } else {
        Color32::from_gray(225)
    };
    ui.painter()
        .rect_filled(rect, Rounding::same(size * 0.2), fill);
    ui.painter().text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        "📦",
        FontId::proportional(size * 0.5),
        ui.visuals().weak_text_color(),
    );
}

// ---------------------------------------------------------------- app state

/// Kept as data (not text) so it re-renders in the new language when the user switches.
enum Status {
    None,
    Reading,
    ReadOk,
    NoIcon,
    Created {
        name: String,
        file: PathBuf,
        desktop: bool,
    },
    SelfInstalled(PathBuf),
    Removed(String),
    Error(desktop::Error),
}

enum Tone {
    Info,
    Ok,
    Err,
}

impl Status {
    fn view(&self, t: &Strings) -> Option<(Tone, String)> {
        Some(match self {
            Status::None => return None,
            Status::Reading => (Tone::Info, t.st_reading.into()),
            Status::ReadOk => (Tone::Info, t.st_read_ok.into()),
            Status::NoIcon => (Tone::Info, t.st_no_icon.into()),
            Status::Created {
                name,
                file,
                desktop,
            } => {
                let mut s = fill(t.st_created, &[("name", name), ("path", &tilde(file))]);
                if *desktop {
                    s = format!("{s}\n{}", t.st_desktop_added);
                }
                (Tone::Ok, format!("{s}\n{}", t.st_open_hint))
            }
            Status::SelfInstalled(p) => {
                (Tone::Ok, fill(t.st_self_installed, &[("path", &tilde(p))]))
            }
            Status::Removed(name) => (Tone::Ok, fill(t.st_removed, &[("name", name)])),
            Status::Error(e) => (Tone::Err, t.error(e)),
        })
    }
}

struct App {
    appimage: Option<PathBuf>,
    name: String,
    comment: String,
    categories: String,
    icon: Option<PathBuf>,
    terminal: bool,
    no_sandbox: bool,
    move_to_apps: bool,
    on_desktop: bool,
    status: Status,
    inspecting: Option<Receiver<Result<Metadata, desktop::Error>>>,
    managed: Vec<Managed>,
    dnd_supported: bool,
    pending_open: Option<PathBuf>,
    show_about: bool,
    bold_font: Option<Vec<u8>>,
    /// Initials icon preview, cached for the name it was rendered for.
    letter_tex: Option<(String, egui::TextureHandle)>,
    settings: Settings,
}

impl App {
    fn new(initial: Option<PathBuf>, settings: Settings) -> Self {
        Self {
            appimage: None,
            name: String::new(),
            comment: String::new(),
            categories: "Utility;".into(),
            icon: None,
            terminal: false,
            no_sandbox: false,
            move_to_apps: true,
            on_desktop: true,
            status: Status::None,
            inspecting: None,
            managed: desktop::list_managed(),
            // winit has no drag-and-drop on native Wayland.
            dnd_supported: std::env::var("WAYLAND_DISPLAY").is_err(),
            pending_open: initial,
            show_about: false,
            bold_font: fonts::bold(),
            letter_tex: None,
            settings,
        }
    }

    fn t(&self) -> &'static Strings {
        self.settings.lang.strings()
    }

    fn set_lang(&mut self, lang: Lang) {
        self.settings.lang = lang;
        self.settings.save();
    }

    fn set_theme(&mut self, ctx: &egui::Context, theme: Theme) {
        self.settings.theme = theme;
        apply_theme(ctx, theme);
        self.settings.save();
    }

    fn theme_name(&self, theme: Theme) -> &'static str {
        let t = self.t();
        match theme {
            Theme::System => t.theme_system,
            Theme::Light => t.theme_light,
            Theme::Dark => t.theme_dark,
        }
    }

    fn pick_appimage(&mut self, ctx: &egui::Context) {
        if let Some(path) = rfd::FileDialog::new()
            .set_title(self.t().dialog_pick_appimage)
            .add_filter("AppImage", &["AppImage", "appimage"])
            .add_filter(self.t().filter_all, &["*"])
            .set_directory(desktop::home().join("Downloads"))
            .pick_file()
        {
            self.load(path, ctx);
        }
    }

    fn load(&mut self, path: PathBuf, ctx: &egui::Context) {
        self.name = desktop::guess_name(&path);
        self.comment.clear();
        self.categories = "Utility;".into();
        self.icon = None;
        self.appimage = Some(path.clone());
        self.status = Status::Reading;

        let (tx, rx) = channel();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let _ = tx.send(desktop::inspect(&path));
            ctx.request_repaint();
        });
        self.inspecting = Some(rx);
    }

    fn poll_inspect(&mut self) {
        let Some(rx) = &self.inspecting else { return };
        let Ok(res) = rx.try_recv() else { return };
        self.inspecting = None;
        match res {
            Ok(m) => {
                if let Some(n) = m.name {
                    self.name = n;
                }
                if let Some(c) = m.comment {
                    self.comment = c;
                }
                if let Some(c) = m.categories {
                    self.categories = c;
                }
                let has_icon = m.icon.is_some();
                self.icon = m.icon;
                self.status = if has_icon {
                    Status::ReadOk
                } else {
                    Status::NoIcon
                };
            }
            Err(e) => self.status = Status::Error(e),
        }
    }

    fn create(&mut self) {
        let Some(appimage) = self.appimage.clone() else {
            return;
        };
        let opts = Options {
            appimage,
            name: self.name.clone(),
            comment: self.comment.clone(),
            categories: self.categories.clone(),
            icon: self.icon.clone(),
            terminal: self.terminal,
            no_sandbox: self.no_sandbox,
            move_to_apps: self.move_to_apps,
            on_desktop: self.on_desktop,
        };
        match desktop::create(&opts) {
            Ok(c) => {
                self.status = Status::Created {
                    name: self.name.trim().to_string(),
                    file: c.desktop_file,
                    desktop: c.desktop_copy.is_some(),
                };
                self.appimage = Some(c.appimage);
                self.managed = desktop::list_managed();
            }
            Err(e) => self.status = Status::Error(e),
        }
    }

    /// Texture of the initials icon for the current name (re-rendered when the name changes).
    fn letter_texture(&mut self, ctx: &egui::Context) -> Option<egui::TextureHandle> {
        let name = self.name.trim().to_string();
        if let Some((n, tex)) = &self.letter_tex {
            if *n == name {
                return Some(tex.clone());
            }
        }
        let img = letter_icon::render(&name, 192, self.bold_font.as_deref()?)?;
        let color = egui::ColorImage::from_rgba_unmultiplied(
            [img.width() as usize, img.height() as usize],
            img.as_raw(),
        );
        let tex = ctx.load_texture("letter-icon", color, egui::TextureOptions::LINEAR);
        self.letter_tex = Some((name, tex.clone()));
        Some(tex)
    }

    // ------------------------------------------------------------ sections

    fn ui_menu(&mut self, ctx: &egui::Context) {
        let t = self.t();
        egui::TopBottomPanel::top("menu").show(ctx, |ui| {
            egui::menu::bar(ui, |ui| {
                ui.menu_button(t.menu_app, |ui| {
                    if ui.button(t.menu_add_self).clicked() {
                        self.status = match desktop::install_self() {
                            Ok(p) => Status::SelfInstalled(p),
                            Err(e) => Status::Error(e),
                        };
                        ui.close_menu();
                    }
                    ui.separator();
                    if ui.button(t.menu_quit).clicked() {
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                });
                ui.menu_button(t.menu_settings, |ui| {
                    ui.menu_button(t.menu_language, |ui| {
                        for lang in Lang::ALL {
                            if ui
                                .radio(self.settings.lang == lang, lang.native_name())
                                .clicked()
                            {
                                self.set_lang(lang);
                                ui.close_menu();
                            }
                        }
                    });
                    ui.menu_button(t.menu_theme, |ui| {
                        for theme in Theme::ALL {
                            if ui
                                .radio(self.settings.theme == theme, self.theme_name(theme))
                                .clicked()
                            {
                                self.set_theme(ctx, theme);
                                ui.close_menu();
                            }
                        }
                    });
                });
                ui.menu_button(t.menu_help, |ui| {
                    if ui.button(t.menu_about).clicked() {
                        self.show_about = true;
                        ui.close_menu();
                    }
                    if ui.button(t.menu_source).clicked() {
                        ctx.open_url(egui::OpenUrl::new_tab(REPO_URL));
                        ui.close_menu();
                    }
                    if ui.button(t.menu_report).clicked() {
                        ctx.open_url(egui::OpenUrl::new_tab(format!("{REPO_URL}/issues")));
                        ui.close_menu();
                    }
                });

                // Quick switches on the right: theme, then language.
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    for lang in Lang::ALL.into_iter().rev() {
                        let code = lang.code().to_uppercase();
                        if ui
                            .selectable_label(self.settings.lang == lang, code)
                            .on_hover_text(lang.native_name())
                            .clicked()
                        {
                            self.set_lang(lang);
                        }
                    }
                    ui.separator();
                    for theme in Theme::ALL.into_iter().rev() {
                        let glyph = match theme {
                            Theme::System => "🖥",
                            Theme::Light => "☀",
                            Theme::Dark => "🌙",
                        };
                        if ui
                            .selectable_label(self.settings.theme == theme, glyph)
                            .on_hover_text(format!("{}: {}", t.menu_theme, self.theme_name(theme)))
                            .clicked()
                        {
                            self.set_theme(ctx, theme);
                        }
                    }
                });
            });
        });
    }

    fn ui_about(&mut self, ctx: &egui::Context) {
        let t = self.t();
        let mut open = self.show_about;
        egui::Window::new(bold(t.about_title, 18.0))
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, vec2(0.0, 0.0))
            .fixed_size(vec2(500.0, 0.0))
            .show(ctx, |ui| {
                ui.vertical_centered(|ui| {
                    ui.add_space(6.0);
                    ui.add(
                        egui::Image::new(egui::include_image!("../assets/icon-128.png"))
                            .fit_to_exact_size(vec2(88.0, 88.0)),
                    );
                    ui.label(bold(APP_NAME, 24.0));
                    ui.label(
                        RichText::new(fill(
                            t.about_version,
                            &[("version", env!("CARGO_PKG_VERSION"))],
                        ))
                        .weak(),
                    );
                    ui.label(t.about_desc);
                });
                ui.add_space(8.0);
                ui.separator();
                ui.add_space(4.0);
                egui::Grid::new("about")
                    .num_columns(2)
                    .spacing([16.0, 10.0])
                    .show(ui, |ui| {
                        ui.label(RichText::new(t.about_author).weak());
                        ui.label(bold(AUTHOR, 17.0));
                        ui.end_row();

                        ui.label(RichText::new("GitHub").weak());
                        ui.hyperlink_to(
                            format!("@{AUTHOR_GITHUB}"),
                            format!("https://github.com/{AUTHOR_GITHUB}"),
                        );
                        ui.end_row();

                        ui.label(RichText::new("Email").weak());
                        ui.hyperlink_to(AUTHOR_EMAIL, format!("mailto:{AUTHOR_EMAIL}"));
                        ui.end_row();

                        ui.label(RichText::new(t.about_source).weak());
                        ui.hyperlink_to(REPO_URL.trim_start_matches("https://"), REPO_URL);
                        ui.end_row();

                        ui.label(RichText::new(t.about_license).weak());
                        ui.label(env!("CARGO_PKG_LICENSE"));
                        ui.end_row();
                    });
                ui.add_space(4.0);
            });
        self.show_about = open;
    }

    fn ui_header(&self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.add(
                egui::Image::new(egui::include_image!("../assets/icon-128.png"))
                    .fit_to_exact_size(vec2(56.0, 56.0)),
            );
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 2.0;
                ui.label(bold(APP_NAME, 30.0));
                ui.label(RichText::new(self.t().subtitle).weak());
            });
        });
    }

    fn ui_pick(&mut self, ui: &mut egui::Ui, busy: bool, hovering_file: bool) {
        let t = self.t();
        card(ui, "1", t.step1, |ui| {
            let v = ui.visuals();
            let zone_fill = if hovering_file {
                ACCENT.gamma_multiply(0.18)
            } else if v.dark_mode {
                Color32::from_gray(30)
            } else {
                Color32::from_gray(246)
            };
            let zone_stroke = if hovering_file {
                Stroke::new(2.0_f32, ACCENT)
            } else {
                Stroke::new(1.0_f32, v.widgets.noninteractive.bg_stroke.color)
            };
            egui::Frame::none()
                .fill(zone_fill)
                .stroke(zone_stroke)
                .rounding(Rounding::same(10.0))
                .inner_margin(Margin::symmetric(16.0, 14.0))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        let btn = egui::Button::new(RichText::new(t.choose_file).size(17.0))
                            .min_size(vec2(150.0, 40.0));
                        if ui.add_enabled(!busy, btn).clicked() {
                            self.pick_appimage(ui.ctx());
                        }
                        if busy {
                            ui.spinner();
                            ui.label(t.reading);
                        } else if self.dnd_supported {
                            ui.label(RichText::new(t.dnd_hint).weak());
                        }
                    });
                    if let Some(p) = &self.appimage {
                        ui.add_space(4.0);
                        ui.add(egui::Label::new(RichText::new(tilde(p)).monospace().weak()).wrap());
                    }
                });
        });
    }

    fn ui_details(&mut self, ui: &mut egui::Ui) {
        let letter = if self.icon.is_none() && self.appimage.is_some() {
            self.letter_texture(ui.ctx())
        } else {
            None
        };
        let t = self.t();
        card(ui, "2", t.step2, |ui| {
            ui.horizontal_top(|ui| {
                // Icon preview + change button.
                ui.vertical(|ui| {
                    ui.set_width(124.0);
                    egui::Frame::none()
                        .rounding(Rounding::same(14.0))
                        .inner_margin(Margin::same(8.0))
                        .fill(if ui.visuals().dark_mode {
                            Color32::from_gray(48)
                        } else {
                            Color32::from_gray(240)
                        })
                        .show(ui, |ui| match (&self.icon, &letter) {
                            (Some(p), _) => {
                                ui.add(icon_image(p, 96.0));
                            }
                            (None, Some(tex)) => {
                                ui.add(egui::Image::new(tex).fit_to_exact_size(vec2(96.0, 96.0)));
                            }
                            (None, None) => icon_placeholder(ui, 96.0),
                        });
                    if ui
                        .add_sized(
                            [124.0, 30.0],
                            egui::Button::new(RichText::new(t.change_icon).size(14.5)),
                        )
                        .clicked()
                    {
                        if let Some(p) = rfd::FileDialog::new()
                            .set_title(t.dialog_pick_icon)
                            .add_filter(t.filter_images, &["png", "svg", "xpm", "ico"])
                            .pick_file()
                        {
                            self.icon = Some(p);
                        }
                    }
                    if self.icon.is_none() && self.appimage.is_some() {
                        ui.label(RichText::new(t.auto_icon).small().weak());
                    }
                });
                ui.add_space(8.0);

                ui.vertical(|ui| {
                    let field = |ui: &mut egui::Ui, label: &str, value: &mut String, hint: &str| {
                        ui.label(RichText::new(label).strong());
                        ui.add(
                            egui::TextEdit::singleline(value)
                                .hint_text(hint)
                                .font(FontId::proportional(17.0))
                                .margin(vec2(10.0, 8.0))
                                .desired_width(f32::INFINITY),
                        );
                        ui.add_space(2.0);
                    };
                    ui.spacing_mut().item_spacing.y = 6.0;
                    field(ui, t.field_name, &mut self.name, t.field_name_hint);
                    field(ui, t.field_comment, &mut self.comment, t.field_comment_hint);
                    field(
                        ui,
                        t.field_categories,
                        &mut self.categories,
                        "Utility;Development;Graphics;Network;Office;…",
                    );
                });
            });
        });
    }

    fn ui_options(&mut self, ui: &mut egui::Ui) {
        let t = self.t();
        card(ui, "3", t.step3, |ui| {
            let opt = |ui: &mut egui::Ui, v: &mut bool, title: &str, help: &str| {
                ui.horizontal_top(|ui| {
                    ui.checkbox(v, RichText::new(title).strong());
                });
                ui.indent(title, |ui| {
                    ui.label(RichText::new(help).weak().small());
                });
            };
            ui.spacing_mut().item_spacing.y = 4.0;
            opt(ui, &mut self.move_to_apps, t.opt_move, t.opt_move_help);
            ui.add_space(4.0);
            opt(ui, &mut self.on_desktop, t.opt_desktop, t.opt_desktop_help);
            ui.add_space(4.0);
            opt(
                ui,
                &mut self.no_sandbox,
                t.opt_no_sandbox,
                t.opt_no_sandbox_help,
            );
            ui.add_space(4.0);
            opt(ui, &mut self.terminal, t.opt_terminal, t.opt_terminal_help);
        });
    }

    fn ui_status(&self, ui: &mut egui::Ui) {
        let Some((tone, text)) = self.status.view(self.t()) else {
            return;
        };
        let (color, icon) = match tone {
            Tone::Info => (ACCENT, "ℹ"),
            Tone::Ok => (GREEN, "✔"),
            Tone::Err => (RED, "✖"),
        };
        egui::Frame::none()
            .fill(color.gamma_multiply(0.15))
            .stroke(Stroke::new(1.0_f32, color.gamma_multiply(0.6)))
            .rounding(Rounding::same(10.0))
            .inner_margin(Margin::symmetric(16.0, 12.0))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal_top(|ui| {
                    ui.label(RichText::new(icon).color(color).size(20.0));
                    ui.add(egui::Label::new(RichText::new(text)).wrap());
                });
            });
    }

    fn ui_managed(&mut self, ui: &mut egui::Ui) {
        let t = self.t();
        let mut to_remove = None;
        let mut reload = false;
        card(ui, "", "", |ui| {
            ui.horizontal(|ui| {
                ui.label(bold(
                    fill(
                        t.launchers_title,
                        &[("count", &self.managed.len().to_string())],
                    ),
                    19.0,
                ));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button(format!("⟳  {}", t.reload)).clicked() {
                        reload = true;
                    }
                });
            });
            ui.add_space(4.0);
            if self.managed.is_empty() {
                ui.label(RichText::new(t.no_launchers).weak());
            }
            for (i, m) in self.managed.iter().enumerate() {
                if i > 0 {
                    ui.separator();
                }
                ui.horizontal(|ui| {
                    match &m.icon {
                        Some(p) => {
                            ui.add(icon_image(p, 40.0));
                        }
                        None => icon_placeholder(ui, 40.0),
                    }
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 0.0;
                        ui.label(bold(&m.name, 17.0));
                        ui.add(
                            egui::Label::new(
                                RichText::new(tilde(Path::new(&m.appimage))).small().weak(),
                            )
                            .truncate(),
                        );
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let del =
                            egui::Button::new(RichText::new(format!("🗑  {}", t.delete)).color(RED));
                        if ui.add(del).on_hover_text(t.delete_hover).clicked() {
                            to_remove = Some(i);
                        }
                    });
                });
            }
        });
        if reload {
            self.managed = desktop::list_managed();
        }
        if let Some(i) = to_remove {
            let m = self.managed[i].clone();
            self.status = match desktop::remove(&m) {
                Ok(()) => Status::Removed(m.name.clone()),
                Err(e) => Status::Error(e),
            };
            self.managed = desktop::list_managed();
        }
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if let Some(p) = self.pending_open.take() {
            self.load(p, ctx);
        }
        self.poll_inspect();
        let busy = self.inspecting.is_some();
        self.ui_menu(ctx);
        self.ui_about(ctx);

        let hovering_file = ctx.input(|i| !i.raw.hovered_files.is_empty());
        let dropped = ctx.input(|i| i.raw.dropped_files.iter().find_map(|f| f.path.clone()));
        if let (Some(p), false) = (dropped, busy) {
            self.load(p, ctx);
        }
        let busy = self.inspecting.is_some();

        let bg = if ctx.style().visuals.dark_mode {
            Color32::from_gray(27)
        } else {
            Color32::from_gray(242)
        };
        egui::CentralPanel::default()
            .frame(egui::Frame::none().fill(bg))
            .show(ctx, |ui| {
                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        egui::Frame::none()
                            .inner_margin(Margin::symmetric(28.0, 24.0))
                            .show(ui, |ui| {
                                ui.spacing_mut().item_spacing.y = 14.0;
                                self.ui_header(ui);
                                ui.add_space(4.0);
                                self.ui_pick(ui, busy, hovering_file);

                                let ready = self.appimage.is_some() && !busy;
                                ui.add_enabled_ui(ready, |ui| {
                                    ui.spacing_mut().item_spacing.y = 14.0;
                                    self.ui_details(ui);
                                    self.ui_options(ui);
                                    let btn = egui::Button::new(
                                        bold(format!("✚  {}", self.t().create), 18.0)
                                            .color(Color32::WHITE),
                                    )
                                    .fill(ACCENT)
                                    .rounding(Rounding::same(10.0));
                                    if ui.add_sized([ui.available_width(), 48.0], btn).clicked() {
                                        self.create();
                                    }
                                });

                                self.ui_status(ui);
                                self.ui_managed(ui);
                            });
                    });
            });
    }
}
