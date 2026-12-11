<p align="center">
  <img src="assets/icon-128.png" width="112" alt="Linux App Launcher icon">
</p>

<h1 align="center">Linux App Launcher</h1>

<p align="center">
  Turn any downloaded <b>AppImage</b> into a real desktop app: listed in your app menu, pinned to the dock, with its own icon, in a few clicks.
</p>

<p align="center">
  <a href="LICENSE"><img alt="License: MIT" src="https://img.shields.io/badge/license-MIT-blue.svg"></a>
  <img alt="Rust" src="https://img.shields.io/badge/made%20with-Rust-orange.svg">
  <img alt="Platform" src="https://img.shields.io/badge/platform-Linux-lightgrey.svg">
</p>

<p align="center">
  <b>English</b> · <a href="README.vi.md">Tiếng Việt</a>
</p>

<p align="center">
  <img src="assets/screenshots/main-en-light.png" width="560" alt="Main window (English, light theme): Bruno's name, description and icon are read from the AppImage; launchers created earlier are listed at the bottom">
</p>

---

## Why?

You download `SomeApp-1.2.3-x86_64.AppImage`, double-click it, and it runs. But it never appears in your
application menu, it has no icon in the dock, and next week you have forgotten where you saved it.

The fix on Linux is a **`.desktop` launcher file**. You have to look up the format, write the file, find an
icon, set the right permissions and put it in the right folder. **Linux App Launcher does all of that for you.**

## Features

- 🌐 **Vietnamese (default) and English UI**: switch any time, no restart needed.
- 🌗 **Light, dark or follow-system theme.**
- 📂 **Pick or drag-and-drop** an `.AppImage` (drag-and-drop works on X11), or right-click an AppImage → *Open With → Linux App Launcher*.
- 🔍 **Reads the app's own metadata**: name, description, categories and icon come from inside the AppImage via `--appimage-extract`. The app is **never executed**, and FUSE is not needed.
- 🔤 **Generates an icon when the app has none**: a coloured tile with the app's initials (*Orca* → **O**, *Bruno Pro* → **BP**). The colour is stable per name.
- 🗂 **Keeps things tidy**: you can move the AppImage into `~/Applications` so it doesn't get lost when you clean up `~/Downloads`.
- 🖥 **Desktop shortcut** (optional), already marked as trusted on GNOME so it launches without the "Untrusted application" prompt.
- 🧪 **Electron fix built in**: one checkbox adds `--no-sandbox`, which many Electron AppImages need on Ubuntu 24.04+.
- 🧹 **Manage launchers you made**: see them all in one list and remove any of them. Removing a launcher **never deletes the AppImage itself**.
- 🔠 Full Unicode text rendering, including Vietnamese diacritics (uses your system's Noto Sans / DejaVu Sans).

| Light theme · English | Dark theme · Tiếng Việt |
|---|---|
| <img src="assets/screenshots/main-en-light.png" width="380" alt="English UI, light theme"> | <img src="assets/screenshots/main-vi-dark.png" width="380" alt="Vietnamese UI, dark theme"> |
| **Icon generated when the app has none** | **Language & theme settings** |
| <img src="assets/screenshots/letter-icon.png" width="380" alt="Initials icon 'O' generated for an app called Orbit"> | <img src="assets/screenshots/settings.png" width="380" alt="Settings menu with Language and Theme submenus"> |
| **About** | |
| <img src="assets/screenshots/about.png" width="380" alt="About dialog"> | |

## Installation

### Build from source

You need **Rust 1.80+** (install it with [rustup](https://rustup.rs)) and a Linux desktop (GNOME, KDE, XFCE, Cinnamon…).

```bash
git clone https://github.com/minhphong306/linux-app-launcher.git
cd linux-app-launcher
cargo build --release
./target/release/linux-app-launcher
```

To add the app itself to your application menu, open **App → Add Linux App Launcher to the application menu**.
This also registers it as an *Open With* handler for AppImage files.

### Runtime requirements

| What | Why | Ubuntu / Debian |
|---|---|---|
| `fontconfig` | finds a system font for the UI and the generated icons | installed by default |
| `desktop-file-utils` | `update-desktop-database` refreshes the menu (optional) | installed by default |
| `libfuse2` | needed to **run** AppImages (not by this tool) | `sudo apt install libfuse2t64` (24.04) / `libfuse2` (22.04) |

## Usage

1. **Choose an AppImage**: click **Choose file…**, drag the file onto the window, or start the app with a path:
   ```bash
   linux-app-launcher ~/Downloads/SomeApp-x86_64.AppImage
   ```
2. **Check the details**: the name, description, categories and icon are filled in automatically. Edit anything you like, or click **Change icon** to use your own PNG / SVG / XPM / ICO.
3. **Pick options**:

   | Option | Default | What it does |
   |---|---|---|
   | Move AppImage to `~/Applications` | ✅ | moves the file so it is not lost when you clean up Downloads (symlinks are left in place) |
   | Desktop shortcut | ✅ | also puts the launcher on your Desktop, marked trusted |
   | Run with `--no-sandbox` | ⬜ | for Electron apps that won't start on Ubuntu 24.04+ (AppArmor) |
   | Run in terminal | ⬜ | for command-line tools |

4. Click **Create launcher**, then press <kbd>Super</kbd> and type the app's name. 🎉

### Language and theme

The UI starts in **Vietnamese**. To switch:

- use the quick switches at the **top-right** of the menu bar: **VI / EN** for the language, and 🖥 (follow system) / ☀ (light) / 🌙 (dark) for the theme, or
- open **Settings → Language** and **Settings → Theme** (in Vietnamese: **Cài đặt → Ngôn ngữ / Giao diện**).

Your choice is saved to `~/.config/linux-app-launcher/settings.conf` and used next time you open the app.

## How it works

For an app called *Bruno*, the tool:

1. Runs `chmod +x` on the AppImage and, if you asked, moves it into `~/Applications/`.
2. Runs `Bruno.AppImage --appimage-extract '*.desktop'` and `--appimage-extract .DirIcon` in a temporary folder, follows the symlinks, and reads the metadata and icon.
3. Copies the icon, or generates an initials icon, to `~/.local/share/icons/linux-app-launcher/bruno.png`.
4. Writes `~/.local/share/applications/appimage-bruno.desktop`:

   ```ini
   [Desktop Entry]
   Type=Application
   Version=1.0
   Name=Bruno
   Comment=Opensource API Client for Exploring and Testing APIs
   Exec="/home/you/Applications/bruno_4.1.0_x86_64_linux.AppImage" --no-sandbox %U
   TryExec=/home/you/Applications/bruno_4.1.0_x86_64_linux.AppImage
   Icon=/home/you/.local/share/icons/linux-app-launcher/bruno.png
   Terminal=false
   Categories=Development;
   StartupWMClass=Bruno
   X-Linux-App-Launcher=true
   ```

5. If you asked for a Desktop shortcut, copies the file to your Desktop and runs `gio set <file> metadata::trusted true`.
6. Runs `update-desktop-database ~/.local/share/applications`.

Everything is written **inside your home directory**. No `sudo` is needed, and nothing is installed system-wide.

The `X-Linux-App-Launcher=true` key marks launchers made by this tool. Only those appear in the list and can be
removed from the app, so launchers created by other programs are never touched.

### Files it creates

| Path | What |
|---|---|
| `~/.local/share/applications/appimage-<name>.desktop` | the launcher |
| `~/.local/share/icons/linux-app-launcher/<name>.{png,svg,xpm}` | the app's icon |
| `~/Desktop/appimage-<name>.desktop` | optional Desktop shortcut |
| `~/Applications/<file>.AppImage` | the AppImage, if you chose to move it |
| `~/.local/share/icons/hicolor/*/apps/linux-app-launcher.png` | this tool's own icon |
| `~/.config/linux-app-launcher/settings.conf` | your language and theme |

## Troubleshooting

<details>
<summary><b>The app doesn't start from the menu, but works from a terminal with <code>--no-sandbox</code></b></summary>

This is an Electron app hitting Ubuntu 24.04's AppArmor restriction on unprivileged user namespaces. Create the
launcher again with **Run with --no-sandbox** ticked.
</details>

<details>
<summary><b>Nothing happens at all / "dlopen(): error loading libfuse.so.2"</b></summary>

Install FUSE 2: `sudo apt install libfuse2t64` (Ubuntu 24.04+) or `sudo apt install libfuse2` (older releases).
</details>

<details>
<summary><b>The Desktop icon shows "Untrusted application"</b></summary>

Right-click it and choose **Allow Launching**. The tool already tries to mark the shortcut as trusted, but some desktop
environments ignore that setting.
</details>

<details>
<summary><b>The new launcher or icon doesn't show up right away</b></summary>

Most desktops pick up new launchers within a few seconds. If yours doesn't, log out and back in.
</details>

<details>
<summary><b>Drag-and-drop does nothing</b></summary>

The windowing library this app uses (winit) does not support drag-and-drop on native Wayland yet. Use the
**Choose file…** button. The drag-and-drop hint is hidden automatically on Wayland.
</details>

<details>
<summary><b>The AppImage name or icon wasn't detected</b></summary>

Very old (type 1) AppImages don't support `--appimage-extract`. Fill in the name yourself. If no icon is found, the tool
generates an initials icon, or you can pick one with **Change icon**.
</details>

## Uninstall

1. Remove your launchers from the list in the app (this keeps the AppImages).
2. Delete the tool's own files:

```bash
rm ~/.local/share/applications/linux-app-launcher.desktop
rm -r ~/.local/share/icons/linux-app-launcher
rm ~/.local/share/icons/hicolor/*/apps/linux-app-launcher.*
rm -r ~/.config/linux-app-launcher
```

## Roadmap

- [x] English UI and language switch (i18n)
- [x] Light / dark theme
- [ ] More languages: [add yours](CONTRIBUTING.md#adding-a-language)!
- [ ] Prebuilt binaries and an AppImage of this tool on GitHub Releases
- [ ] Detect newer versions of an AppImage and update the launcher
- [ ] Edit existing launchers
- [ ] Flatpak / Snap-friendly paths

## Project structure

```
src/
├── main.rs         # UI (egui): window, menu, About dialog, cards
├── desktop.rs      # inspect AppImages, create / list / remove launchers
├── i18n.rs         # UI translations (Vietnamese, English)
├── settings.rs     # saved preferences: language, theme
├── letter_icon.rs  # generated initials icons
└── fonts.rs        # system font lookup via fontconfig
assets/
├── icon.svg        # app icon source (PNG sizes generated from it)
└── screenshots/
examples/
└── render_icon.rs  # regenerates assets/icon-*.png from icon.svg
```

## Contributing

Bug reports, ideas and pull requests are very welcome! Please read **[CONTRIBUTING.md](CONTRIBUTING.md)** first.

## Author

**Phong Do**: [@minhphong306](https://github.com/minhphong306) · [dominhphong306@gmail.com](mailto:dominhphong306@gmail.com)

## License

[MIT](LICENSE) © 2026 Phong Do
