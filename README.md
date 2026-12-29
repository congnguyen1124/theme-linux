# CN Desktop

**Khung desktop Linux độc lập với KDE, có shell và trình quản lý file viết bằng Rust.**

CN Desktop dùng **niri làm Wayland compositor**, **Iced 0.14.0** cho UI và
**iced_layershell 0.19.1** cho panel/dock/background thật trên Wayland. Niri cũng
được viết bằng Rust. Project cung cấp phần giao diện riêng và file manager riêng;
niri là compositor có sẵn được dùng lại. Không cần chạy Plasma, KWin hay Dolphin.

![CN Files với tab thư mục và grid](docs/previews/cn-files-grid-tiny-skia.png)

*UI thật từ Rust/Iced, render offscreen bằng tiny-skia với dữ liệu mẫu. Ảnh này
không phải ảnh chụp một session Wayland đang chạy.*

![Widget dock CN Desktop](docs/previews/cn-shell-dock-tiny-skia.png)

*Dock của shell, cũng được render offscreen từ widget Rust thật.*

Đây là **MVP để phát triển desktop**, chưa phải bộ desktop hoàn thiện có đủ tính
năng hằng ngày. Nền, dock, thanh trên và browser file đã có code hoạt động. Các phần
như session lock, notification, taskbar, control center và file operations còn
được mô tả trong [lộ trình](docs/ROADMAP.vi.md).

## Chạy nhanh

Cần Linux, Rust stable và native build dependencies Wayland/xkbcommon. Để chạy
cả desktop cần **niri >= 25.05** cùng `niri-session`/service files từ gói của distro.
Đọc [SETUP.vi.md](docs/SETUP.vi.md) để cài đúng môi trường của bạn.

```bash
# Từ thư mục project đã giải nén:
cargo build --workspace --locked

# Thử file manager trong desktop hiện tại:
cargo run --locked -p cn-files -- "$HOME"

# Thử toàn bộ desktop trong một cửa sổ riêng (cần niri):
bash scripts/run-nested.sh
```

`Mod` là Alt khi niri chạy nested, là Super/Windows khi chạy phiên đăng nhập riêng.
Trong nested session, Alt+Shift+E hiện hộp xác nhận thoát.

## Có gì trong bản đầu?

| Thành phần | Đã có |
|---|---|
| Desktop | Wallpaper vector riêng; cửa sổ nổi tự do qua cấu hình niri |
| Panel | Thanh trên cùng, tên desktop, nút Files/Workspaces, ngày giờ địa phương |
| Dock | Các launcher Files, Terminal, Browser, Overview; tùy chỉnh bằng TOML |
| File manager | Tab thư mục, Back/Forward/Up, thanh địa chỉ, sidebar vị trí thường dùng |
| Hiển thị file | Grid/list, lọc tên trong thư mục hiện tại, bật/tắt file ẩn |
| Mở file | Chuyển đường dẫn thật cho `xdg-open`, dùng ứng dụng mặc định |
| Phản hồi UI | Đọc thư mục trên worker, tối đa hai scan cùng lúc, hủy yêu cầu cũ |
| Lỗi và thư mục lớn | Hiển thị lỗi, xử lý symlink/tên không UTF-8, giới hạn và phân trang rõ ràng |
| Tích hợp Linux | Cấu hình session riêng, script chạy nested, cài và gỡ project |

**Dock hiện là launcher**; chưa hiển thị danh sách ứng dụng/cửa sổ đang chạy.
**CN Files hiện là file browser**; chưa copy, move, rename, delete, trash hay thumbnail.
Nó đọc dữ liệu thật và mở file thật, không dùng dữ liệu giả trong UI.

Mỗi tab giữ lịch sử, bộ lọc và chế độ file ẩn riêng. Click một lần để mở folder/file.
Filter chỉ áp dụng cho thư mục đang xem. Tối đa **10.000 entry** được đọc trong mỗi
lần scan; nếu vượt ngưỡng, UI hiện rõ danh sách một phần. Grid chia trang 60 item,
list 150 item. Đây là giới hạn MVP, chưa phải virtualization toàn bộ thư mục.

## Kiến trúc

```mermaid
flowchart TD
    Session["CN Desktop session"] --> Niri["niri · Wayland compositor"]
    Niri --> Shell["CN Shell · panel / dock / background"]
    Niri --> Files["CN Files · cửa sổ quản lý thư mục"]
    Niri --> Apps["Ứng dụng Linux khác"]
    Files --> Core["cn-core · tab / history / request state"]
    Files --> Platform["cn-platform · filesystem / process"]
```

| Đường dẫn | Nội dung | Nơi bắt đầu đọc |
|---|---|---|
| `apps/cn-shell/` | Surface Wayland thật và theme của desktop | `src/main.rs`, `src/config.rs` |
| `apps/cn-files/` | Presentation, message/update/view, công việc nền | `src/app.rs`, `src/view.rs` |
| `crates/cn-core/` | Domain thuần Rust, không phụ thuộc GUI | `src/lib.rs` |
| `crates/cn-platform/` | Adapter hệ điều hành | `src/files.rs`, `src/process.rs` |
| `packaging/` | Cấu hình compositor/shell và login entry | `config/niri.kdl`, `config/shell.toml` |
| `scripts/` | Chạy thử, cài và gỡ | `run-nested.sh`, `install-user.sh` |
| `docs/` | Giải thích kiến trúc, thiết lập và lộ trình | `ARCHITECTURE.vi.md` |

Nếu quen Android/Clean Architecture, `cn-core` tương tự domain; `cn-platform` là
adapter hệ điều hành; `apps/*` giữ presentation. Iced dùng State → Message → Update
→ View, gần với cách tổ chức MVI/luồng state một chiều.

## Tùy biến UI

- Đổi màu/khoảng cách file manager: `apps/cn-files/src/style.rs` và `view.rs`.
- Đổi panel/dock: `apps/cn-shell/src/main.rs`.
- Đổi wallpaper: `apps/cn-shell/src/wallpaper.svg`.
- Đổi app trên dock: `~/.config/cn-desktop/shell.toml` sau khi cài.
- Đổi phím tắt/window behavior: `~/.config/cn-desktop/niri.kdl`.

Ví dụ một launcher:

```toml
[[dock]]
label = "Terminal"
icon = "terminal"
program = "foot"
args = []
```

`program` và `args` là lệnh/đối số riêng; không ghép thành chuỗi shell. Restart
process shell sau khi sửa TOML. Artwork trong project là vector riêng, không dùng
tài nguyên giao diện của Apple.

### Phím tắt CN Files

| Phím | Hành động |
|---|---|
| Ctrl+T | Tab mới, mở tại thư mục hiện tại |
| Ctrl+W | Đóng tab hiện tại, giữ ít nhất một tab |
| Ctrl+Tab | Chuyển tab kế tiếp |
| Ctrl+L | Chọn thanh địa chỉ |
| Ctrl+F | Focus bộ lọc tên |
| Ctrl+H | Bật/tắt file ẩn |
| Alt+Left / Alt+Right | Back / Forward |
| Alt+Up | Thư mục cha |
| F5 | Đọc lại thư mục |

## Cài thành session riêng

Sau khi thử nested và chuẩn bị niri cùng các thư viện trên distro:

```bash
# Build release và cài binary/config cho tài khoản hiện tại:
bash scripts/install-user.sh

# Chỉ đăng ký entry cho màn hình đăng nhập:
sudo bash scripts/install-session.sh
```

Đăng xuất và chọn **CN Desktop** ở màn hình đăng nhập. `install-user.sh` giữ cấu
hình đã tồn tại, đồng thời đăng ký CN Files vào danh sách ứng dụng của tài khoản.
Ứng dụng mặc định mở các loại file vẫn theo cấu hình MIME của bạn.
Các script được cung cấp để bạn chủ động chạy trên máy Linux;
việc tạo project không tự cài session vào máy của bạn.

Hướng dẫn từng bước, prerequisite theo distro và cách gỡ nằm trong
[SETUP.vi.md](docs/SETUP.vi.md).

## Hiệu năng và dependency

Rust cung cấp quyền kiểm soát memory và concurrency, nhưng tốc độ UI còn phụ
thuộc layout, I/O, GPU, driver và repaint. Chưa có benchmark so sánh với KDE trên
máy mục tiêu. Những lựa chọn đã có trong code:

- UI không chờ đọc thư mục; hai scan chạy song song tối đa.
- Kết quả có tab ID và generation để bỏ dữ liệu đã lỗi thời.
- Worker kiểm tra cancellation giữa các entry; không thể ngắt syscall đang bị
  kernel giữ trên mount chậm, nhưng worker không cản UI hoặc runtime shutdown.
- Danh sách widget bị giới hạn theo trang; bộ lọc được cache khi dữ liệu thay đổi.
- Wallpaper/dock không có timer vẽ liên tục; panel chỉ cập nhật đồng hồ mỗi 30 giây.
- Shell/file manager là process riêng; lỗi ứng dụng không làm mất compositor.

Ba process cho ba loại surface có thể giữ nhiều tài nguyên renderer hơn. Khi UI
ổn định, có thể gom các surface vào một daemon đa surface để chia sẻ tài nguyên.

Giữ `Cargo.lock` và dùng `--locked`. Hai dependency `winit-core`/`winit-common`
được pin beta.2 để khớp với iced_layershell 0.19.1; beta.5 gây lỗi compile ở upstream.
Không sửa source trong Cargo registry để build. Release profile dùng tối ưu mức 3,
thin LTO và một codegen unit.

## Kiểm tra

```bash
cargo fmt --all -- --check
cargo check --workspace --locked
cargo test --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
```

Xem [VALIDATION.vi.md](docs/VALIDATION.vi.md) để biết những kiểm tra thực tế đã chạy
trong bản giao này và các phần vẫn cần thử trên máy Linux của bạn.

## Phát triển tiếp

1. Hoàn thiện file operations với progress, cancel, conflict policy và Trash.
2. Dùng niri IPC event stream để dock theo dõi/focus cửa sổ.
3. Tích hợp notification, portal, authentication agent, lock/idle và tray.
4. Thêm control center cho âm thanh/mạng/Bluetooth/nguồn.
5. Đo hiệu năng và kiểm tra HiDPI, nhiều màn hình, hotplug, driver/GPU mục tiêu.
6. Nếu mục tiêu lâu dài là compositor tự viết, tạo backend Smithay riêng. Giữ shell
   và file manager giao tiếp qua protocol để không phải viết lại chúng.

Chi tiết: [ARCHITECTURE.vi.md](docs/ARCHITECTURE.vi.md),
[ROADMAP.vi.md](docs/ROADMAP.vi.md), [SOURCES.md](docs/SOURCES.md).

Code CN Desktop theo giấy phép MIT trong `LICENSE`. Dependencies giữ giấy phép
riêng; niri được cài độc lập và dùng giấy phép của upstream.
