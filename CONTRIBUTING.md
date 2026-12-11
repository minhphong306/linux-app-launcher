# Contributing to Linux App Launcher

Thanks for taking the time to contribute! 🎉
Bug reports, feature ideas, docs fixes, translations and code are all welcome.

> Tiếng Việt: bạn có thể viết issue và PR bằng tiếng Việt hoặc tiếng Anh, cả hai đều được.

## Table of contents

- [Code of conduct](#code-of-conduct)
- [Reporting bugs](#reporting-bugs)
- [Suggesting features](#suggesting-features)
- [Development setup](#development-setup)
- [Project layout](#project-layout)
- [Coding guidelines](#coding-guidelines)
- [Safety rules](#safety-rules-please-read)
- [Testing](#testing)
- [Commit messages](#commit-messages)
- [Pull request checklist](#pull-request-checklist)
- [Translations](#translations)
- [Adding a language](#adding-a-language)
- [Updating the icon and screenshots](#updating-the-icon-and-screenshots)

## Code of conduct

Be kind and respectful. Assume good intent, keep discussions technical, and help newcomers.
Harassment or personal attacks are not tolerated.

## Reporting bugs

Search the [existing issues](https://github.com/minhphong306/linux-app-launcher/issues) first. When you open a new one, include:

- **Distro and version** (e.g. Ubuntu 24.04) and **desktop environment** (GNOME 46, KDE Plasma 6…)
- **Session type**: the output of `echo $XDG_SESSION_TYPE` (`x11` or `wayland`)
- **App version**: shown in *Trợ giúp → Về tác giả…* (*Help → About…*)
- The **AppImage** you used (name and download link) if the problem is specific to it
- What you expected, what happened, and the steps to reproduce
- If a launcher is wrong, paste the generated `.desktop` file from `~/.local/share/applications/`
- Any terminal output: run `./target/release/linux-app-launcher` from a terminal to see it

## Suggesting features

Open an issue describing the **problem** you want solved, not only the solution. Check the
[Roadmap](README.md#roadmap) first. If you plan to work on something big, discuss it in an issue before writing the code.

## Development setup

Requirements: **Rust 1.80+** via [rustup](https://rustup.rs), plus `fontconfig` and a Linux desktop.

```bash
git clone https://github.com/minhphong306/linux-app-launcher.git
cd linux-app-launcher
rustup component add rustfmt clippy

cargo run                     # debug build, opens the window
cargo run -- path/to/App.AppImage   # open with a file pre-selected
cargo build --release         # optimised binary in target/release/
```

## Project layout

| File | Responsibility |
|---|---|
| `src/main.rs` | UI only (egui/eframe): layout, menu, About dialog, state |
| `src/desktop.rs` | file-system logic: inspect AppImages, create / list / remove launchers, Desktop Entry escaping |
| `src/i18n.rs` | every UI string, per language (`Lang`, `Strings`, `VI`, `EN`) |
| `src/settings.rs` | saved preferences (language, theme) in `~/.config/linux-app-launcher/settings.conf` |
| `src/letter_icon.rs` | generated initials icons (pure function: name + font → image) |
| `src/fonts.rs` | system font lookup through `fc-match` |
| `assets/icon.svg` | app icon source; PNGs are generated from it |
| `examples/render_icon.rs` | renders `assets/icon-*.png` from the SVG |

Keep **logic out of `main.rs`**: anything that touches files or could be unit-tested belongs in `desktop.rs` or its own module.

## Coding guidelines

- Format with `cargo fmt` (CI-style check: `cargo fmt --check`).
- No clippy warnings: `cargo clippy --all-targets -- -D warnings`.
- Return `Result<_, String>` with a **user-facing message** from functions the UI calls. Don't `unwrap()` on I/O.
- Never block the UI thread on slow work (extracting an AppImage, for example). Use a background thread and a channel, as `App::load` does.
- Follow the [Desktop Entry spec](https://specifications.freedesktop.org/desktop-entry-spec/latest/). Quote `Exec=` arguments with `exec_quote`.
- **No hard-coded UI text.** Every user-visible string goes in `src/i18n.rs` and must be added to **all** languages
  (see [Translations](#translations)). Errors from `desktop.rs` are returned as `desktop::Error { kind, detail }` and
  translated by `Strings::error`.
- **Both themes.** If you pick colours by hand, check `ui.visuals().dark_mode` and test light and dark.
- Comments explain *why*, not *what*.

## Safety rules (please read)

This tool writes to users' home directories, so these rules are **non-negotiable**:

1. **Never delete or overwrite an AppImage.** Removing a launcher removes only the `.desktop` file, its icon and the Desktop copy.
2. **Only touch launchers we created**, identified by `X-Linux-App-Launcher=true` (or the legacy `X-AppImage-Launcher=true`).
3. **Never execute the app** during inspection. Only use `--appimage-extract <pattern>` inside a temporary folder, with a timeout.
4. **No `sudo`, and no writes outside `$HOME`** (and `$XDG_DATA_HOME`).
5. **Don't follow symlinks when moving files.** Moving a symlink's target would surprise the user.
6. **Don't add network access** without discussing it in an issue first.

## Testing

```bash
cargo test                                   # unit tests
APPIMAGE=~/Downloads/Some.AppImage \
  cargo test inspect_real -- --ignored --nocapture   # inspect a real AppImage
```

- Add unit tests for new pure logic (parsing, escaping, naming, icon rendering).
- For UI changes, test manually on **both X11 and Wayland** if you can, in **light and dark** themes, and attach a screenshot to the PR.
- To try things without touching your real launchers, run the app with a throw-away home:
  ```bash
  mkdir -p /tmp/lal-home && HOME=/tmp/lal-home cargo run
  ```

## Commit messages

Use [Conventional Commits](https://www.conventionalcommits.org/):

```
feat: generate initials icon when the AppImage has none
fix: keep symlinked AppImages in place when moving
docs: add Wayland drag-and-drop note
refactor(desktop): split inspect() into smaller helpers
```

Allowed types: `feat`, `fix`, `docs`, `style`, `refactor`, `perf`, `test`, `build`, `ci`, `chore`.

## Pull request checklist

- [ ] Branch from `main`; one topic per PR
- [ ] `cargo fmt --check` passes
- [ ] `cargo clippy --all-targets -- -D warnings` passes
- [ ] `cargo test` passes, and new logic has tests
- [ ] Manually tested; screenshot attached for UI changes
- [ ] The [safety rules](#safety-rules-please-read) are respected
- [ ] New UI text added to **every** language in `src/i18n.rs`
- [ ] Checked in light **and** dark theme
- [ ] README / README.vi.md updated if behaviour or options changed

## Translations

All UI text lives in [`src/i18n.rs`](src/i18n.rs): one `Strings` struct, with one constant per language (`VI`, `EN`).
Vietnamese is the default.

- **To add a string:** add a field to `Strings`, then fill it in for **every** language. The compiler will tell you if you missed one.
- **Placeholders** use `{name}` syntax and are filled with `i18n::fill`, e.g. `"Version {version}"`. Keep the same placeholders in every language. The test `templates_keep_their_placeholders` checks the existing ones.
- **Status messages** are stored as data (`Status` in `main.rs`) and turned into text when drawn, so switching language
  re-translates what is already on screen. Do the same for new messages.
- Keep translations natural rather than word-for-word. Keep them short enough to fit at the default window width (760 px).

## Adding a language

1. Add a variant to `Lang` and extend `Lang::ALL`, `code()`, `from_code()`, `native_name()` and `strings()`.
2. Copy the `EN` constant, rename it (e.g. `DE`) and translate every value.
3. Run `cargo test`, then check the whole UI in that language, in light and dark themes, for text that is cut off.
4. Add the language to the README feature list.

## Updating the icon and screenshots

- **App icon:** edit `assets/icon.svg`, then regenerate the PNGs with `cargo run --example render_icon` and commit both.
- **Screenshots** (`assets/screenshots/`): take them in a throw-away home (see [Testing](#testing)) with sample AppImages,
  so no personal paths or data end up in the repo. Keep the window at its default width (760 px).
  The current set is: `main-en-light.png`, `main-vi-dark.png`, `letter-icon.png`, `settings.png`, `about.png`.

## License

By contributing, you agree that your contributions will be licensed under the [MIT License](LICENSE).
