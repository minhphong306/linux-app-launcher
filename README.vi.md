<p align="center">
  <img src="assets/icon-128.png" width="112" alt="Icon Linux App Launcher">
</p>

<h1 align="center">Linux App Launcher</h1>

<p align="center">
  Biến file <b>AppImage</b> tải trên mạng về thành ứng dụng thật sự: có trong menu ứng dụng, ghim được lên dock, có icon riêng, chỉ với vài cú click.
</p>

<p align="center">
  <a href="README.md">English</a> · <b>Tiếng Việt</b>
</p>

<p align="center">
  <img src="assets/screenshots/main-vi-dark.png" width="560" alt="Cửa sổ chính (tiếng Việt, giao diện tối): tên, mô tả và icon của Bruno được đọc từ AppImage; bên dưới là danh sách launcher đã tạo">
</p>

---

## Tại sao cần app này?

Bạn tải `SomeApp-1.2.3-x86_64.AppImage` về, bấm đúp để chạy. Nhưng app không có trong menu ứng dụng, không có icon
trên dock, và tuần sau bạn quên mất đã để file ở đâu.

Trên Linux, cách làm đúng là tạo một **file launcher `.desktop`**. Bạn phải tra cứu định dạng, tự viết file, tìm icon,
chỉnh quyền và đặt file vào đúng thư mục. **Linux App Launcher làm hết những việc đó giúp bạn.**

## Tính năng

- 🌐 **Giao diện tiếng Việt (mặc định) và tiếng Anh**: đổi lúc nào cũng được, không cần mở lại app.
- 🌗 **Giao diện sáng, tối hoặc theo hệ thống.**
- 📂 **Chọn file hoặc kéo-thả** `.AppImage` vào cửa sổ (kéo-thả chỉ chạy trên X11), hoặc chuột phải vào file → *Open With → Linux App Launcher*.
- 🔍 **Tự đọc thông tin của app**: tên, mô tả, nhóm (categories) và icon được lấy từ bên trong AppImage bằng `--appimage-extract`. App **không bị chạy** và không cần FUSE.
- 🔤 **Tự tạo icon nếu app không có**: một ô màu với chữ cái đầu của tên (*Orca* → **O**, *Bruno Pro* → **BP**). Mỗi tên luôn ra cùng một màu.
- 🗂 **Gọn gàng**: có thể chuyển AppImage vào `~/Applications` để không lỡ tay xoá mất khi dọn `~/Downloads`.
- 🖥 **Shortcut trên Desktop** (tuỳ chọn), được đánh dấu tin cậy sẵn trên GNOME nên bấm là chạy.
- 🧪 **Sửa lỗi Electron**: một ô tick để thêm `--no-sandbox`, cần cho nhiều app Electron trên Ubuntu 24.04+.
- 🧹 **Quản lý launcher**: xem các launcher đã tạo trong một danh sách và xoá cái nào không dùng nữa. Xoá launcher **không bao giờ xoá file AppImage**.
- 🇻🇳 Hiển thị tiếng Việt chuẩn (dùng font Noto Sans / DejaVu Sans có sẵn trên máy).

| Giao diện tối · Tiếng Việt | Giao diện sáng · English |
|---|---|
| <img src="assets/screenshots/main-vi-dark.png" width="380" alt="Tiếng Việt, giao diện tối"> | <img src="assets/screenshots/main-en-light.png" width="380" alt="Tiếng Anh, giao diện sáng"> |
| **Icon tự tạo khi app không có icon** | **Cài đặt ngôn ngữ và giao diện** |
| <img src="assets/screenshots/letter-icon.png" width="380" alt="Icon chữ 'O' tự tạo cho app Orbit"> | <img src="assets/screenshots/settings.png" width="380" alt="Menu Cài đặt với Ngôn ngữ và Giao diện"> |

## Cài đặt

### Build từ mã nguồn

Cần **Rust 1.80+** (cài bằng [rustup](https://rustup.rs)) và một môi trường desktop Linux (GNOME, KDE, XFCE, Cinnamon…).

```bash
# Nếu chưa có Rust:
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source ~/.cargo/env

git clone https://github.com/minhphong306/linux-app-launcher.git
cd linux-app-launcher
cargo build --release
./target/release/linux-app-launcher
```

Để đưa chính app này vào menu ứng dụng, chọn **Ứng dụng → Thêm Linux App Launcher vào menu ứng dụng**. Bước này cũng
đăng ký app vào mục *Open With* (Mở bằng) cho file AppImage.

### Yêu cầu khi chạy

| Gói | Để làm gì | Ubuntu / Debian |
|---|---|---|
| `fontconfig` | tìm font hệ thống cho giao diện và icon tự tạo | có sẵn |
| `desktop-file-utils` | `update-desktop-database` làm mới menu (không bắt buộc) | có sẵn |
| `libfuse2` | để **chạy** AppImage (app này không cần) | `sudo apt install libfuse2t64` (24.04) / `libfuse2` (22.04) |

## Cách dùng

1. **Chọn AppImage**: bấm **Chọn file…**, kéo-thả file vào cửa sổ, hoặc mở app kèm đường dẫn:
   ```bash
   linux-app-launcher ~/Downloads/SomeApp-x86_64.AppImage
   ```
2. **Kiểm tra thông tin**: tên, mô tả, nhóm và icon đã được điền sẵn. Sửa lại nếu muốn, hoặc bấm **Đổi icon** để chọn ảnh PNG / SVG / XPM / ICO.
3. **Chọn tuỳ chọn**:

   | Tuỳ chọn | Mặc định | Tác dụng |
   |---|---|---|
   | Chuyển AppImage vào `~/Applications` | ✅ | tránh mất file khi dọn Downloads (symlink thì giữ nguyên chỗ) |
   | Tạo shortcut trên Desktop | ✅ | thêm biểu tượng ra màn hình nền, đã đánh dấu tin cậy |
   | Chạy với `--no-sandbox` | ⬜ | cho app Electron không mở được trên Ubuntu 24.04+ (do AppArmor) |
   | Chạy trong terminal | ⬜ | cho công cụ dòng lệnh |

4. Bấm **Tạo launcher**, rồi nhấn phím <kbd>Super</kbd> và gõ tên app. 🎉

### Ngôn ngữ và giao diện

App mặc định dùng **tiếng Việt**. Để đổi:

- dùng các nút nhanh ở **góc trên bên phải** thanh menu: **VI / EN** để đổi ngôn ngữ, 🖥 (theo hệ thống) / ☀ (sáng) / 🌙 (tối) để đổi giao diện, hoặc
- vào menu **Cài đặt → Ngôn ngữ** và **Cài đặt → Giao diện**.

Lựa chọn được lưu vào `~/.config/linux-app-launcher/settings.conf` và dùng lại cho lần mở sau.

## Cách hoạt động

Ví dụ với app *Bruno*, công cụ sẽ:

1. `chmod +x` cho file AppImage, và nếu được chọn thì chuyển file vào `~/Applications/`.
2. Chạy `--appimage-extract '*.desktop'` và `--appimage-extract .DirIcon` trong thư mục tạm, đi theo các symlink để đọc thông tin và icon.
3. Copy icon, hoặc tạo icon chữ cái, vào `~/.local/share/icons/linux-app-launcher/bruno.png`.
4. Ghi file `~/.local/share/applications/appimage-bruno.desktop` (xem ví dụ đầy đủ trong [README tiếng Anh](README.md#how-it-works)).
5. Nếu được chọn: copy launcher ra Desktop và chạy `gio set <file> metadata::trusted true`.
6. Chạy `update-desktop-database`.

Mọi thứ chỉ được ghi **trong thư mục home** của bạn: không cần `sudo`, không cài gì ra hệ thống.

Các launcher do app tạo được đánh dấu bằng key `X-Linux-App-Launcher=true`. Chỉ những launcher này mới hiện trong
danh sách và xoá được từ app, nên launcher do chương trình khác tạo sẽ không bao giờ bị đụng tới.

## Xử lý sự cố

- **Bấm vào app không mở, nhưng chạy bằng terminal với `--no-sandbox` thì được**: đây là app Electron bị AppArmor của
  Ubuntu 24.04 chặn. Hãy tạo lại launcher với ô **Chạy với --no-sandbox** được tick.
- **Không có gì xảy ra / lỗi `libfuse.so.2`**: cài `sudo apt install libfuse2t64` (Ubuntu 24.04+) hoặc `libfuse2` (bản cũ hơn).
- **Icon trên Desktop báo "Untrusted application"**: chuột phải vào icon và chọn **Allow Launching**.
- **Launcher hoặc icon mới chưa hiện ra**: thường chỉ mất vài giây. Nếu vẫn không thấy, đăng xuất rồi đăng nhập lại.
- **Kéo-thả không có tác dụng**: thư viện cửa sổ (winit) chưa hỗ trợ kéo-thả trên Wayland. Dùng nút **Chọn file…**.
- **Không đọc được tên hoặc icon**: AppImage đời cũ (type 1) không hỗ trợ `--appimage-extract`. Hãy tự nhập tên; nếu không có icon, app sẽ tự tạo icon chữ cái.

## Gỡ cài đặt

1. Xoá các launcher đã tạo trong danh sách của app (file AppImage vẫn được giữ).
2. Xoá các file của chính app này:

```bash
rm ~/.local/share/applications/linux-app-launcher.desktop
rm -r ~/.local/share/icons/linux-app-launcher
rm ~/.local/share/icons/hicolor/*/apps/linux-app-launcher.*
rm -r ~/.config/linux-app-launcher
```

## Đóng góp

Rất hoan nghênh báo lỗi, góp ý và pull request! Đọc **[CONTRIBUTING.md](CONTRIBUTING.md)** trước khi bắt đầu.

## Tác giả

**Phong Do**: [@minhphong306](https://github.com/minhphong306) · [dominhphong306@gmail.com](mailto:dominhphong306@gmail.com)

## Giấy phép

[MIT](LICENSE) © 2026 Phong Do
