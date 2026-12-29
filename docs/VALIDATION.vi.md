# Kiểm tra bản scaffold

Ngày kiểm tra: **28/12/2026**.

## Môi trường build

- Linux x86_64, Debian 13 trong môi trường phát triển.
- Rust `1.101.0`, toolchain stable.
- Iced `0.14.0`, iced_layershell `0.19.1`.
- Dependency graph được lưu trong `Cargo.lock`.
- Build sử dụng profile dev; chưa đo hiệu năng của release build trên máy người dùng.

Ubuntu/Kubuntu là hệ điều hành mục tiêu người dùng đã xác nhận. Hướng dẫn package
cho hệ này có trong `SETUP.vi.md`; bản giao chưa được cài vào máy Ubuntu của bạn.

## Những kiểm tra đã đạt

| Kiểm tra | Kết quả |
|---|---|
| `cargo check --workspace --locked` | Đạt |
| `cargo build --workspace --locked` | Build và link thành công hai chương trình |
| `cargo test --workspace --locked` | 19 unit tests đạt; test headless là opt-in |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | Đạt |
| `cn-files --help`, `cn-shell --help` | Chạy thành công binary đã build |
| Manifest TOML, config TOML, SVG assets | Parse thành công |
| Cú pháp Bash các script cài/chạy/gỡ | Đạt |
| `bash scripts/tests/session-lifecycle.sh` | 6/6 trường hợp với command giả lập đạt |

Các test tập trung vào hành vi có rủi ro thực:

- Request cũ không ghi đè thư mục mới, không phục hồi tab đã đóng.
- Refresh cùng đường dẫn vẫn phân biệt thế hệ request.
- Mỗi tab giữ history/filter riêng; đi sang nhánh khác bỏ Forward cũ.
- Broken symlink và filename không phải UTF-8 giữ nguyên đường dẫn thực.
- Thanh địa chỉ chưa sửa không biến tên không UTF-8 thành tên khác.
- Scanner thông báo partial listing khi đạt giới hạn, xử lý cancellation/lỗi.
- Program/arguments được truyền nguyên vẹn, không qua shell expansion.
- Cấu hình launcher/đồng hồ sai được phát hiện trước khi chạy shell.

Các kiểm tra vòng đời session chạy trong fixture riêng, dùng command giả lập
cho systemd/D-Bus/niri. Chúng kiểm tra việc khôi phục môi trường, bảo toàn exit
code và từ chối khởi chạy chồng session. Đây là kiểm tra logic script nhánh
systemd; chưa phải kiểm tra đăng nhập thật hoặc nhánh dinit trên hệ thống thật.

## UI headless

Đã dùng thư viện chính thức `iced_test 0.14.0` với software renderer `tiny-skia`
để vẽ trực tiếp widget Rust của CN Files, không mở cửa sổ hay socket Wayland.

- Render grid và list ở 1100 × 740 logical pixels, xuất PNG 2200 × 1480.
- Click ô tìm kiếm thật, gõ `rust`, kiểm tra bộ lọc còn một kết quả.
- Click card thư mục thật, kiểm tra yêu cầu điều hướng và lịch sử được cập nhật.

Hai test headless CN Files đã chạy đạt. Data trong preview được khai báo rõ là
fixture, không đọc hoặc mở file của người dùng. Ảnh nằm trong `docs/previews/`.
Runtime thông thường vẫn gọi filesystem adapter để đọc file thật.

CN Shell cũng đã chạy đạt một test xuất riêng widget panel, dock và background. Đồng hồ
trong fixture được cố định để ảnh không thay đổi theo thời gian. Kiểm tra này
chỉ xác nhận widget/rendering; layer placement, exclusive zone và input focus
trên compositor vẫn cần thử native.

Tổng cộng **3 test headless đã chạy đạt** khi gọi có chủ đích. Kiểm tra hình nền
phát hiện một khoảng hở khi aspect ratio khác SVG; `ContentFit::Cover` đã được
áp dụng và kiểm tra lại để wallpaper phủ toàn bộ viewport.

Chạy lại có chủ đích:

```bash
ICED_TEST_BACKEND=tiny-skia cargo test --locked -p cn-files headless:: -- --ignored
ICED_TEST_BACKEND=tiny-skia cargo test --locked -p cn-shell headless:: -- --ignored
```

Mặc định PNG được ghi/so sánh tại `target/previews/`. Có thể đặt `CN_PREVIEW_DIR`
để chọn thư mục khác. Pixel snapshot phụ thuộc font/renderer; dùng baseline riêng
cho môi trường test của bạn. Các test này được ignore trong lệnh unit test thông
thường vì chúng chủ động xuất ảnh.

## Giới hạn kiểm chứng

Môi trường hiện tại từ chối tạo Unix socket (`AF_UNIX`, lỗi `EPERM`). Vì vậy chưa
khởi chạy được compositor Wayland và chưa kiểm tra surface trên một session thật.
Việc build thành công không tự chứng minh mọi hành vi Wayland/driver đã đúng.

Chưa chạy `niri validate`: môi trường không có binary niri tương thích. Script
`run-nested.sh` và launcher session sẽ chạy bước này trên máy có niri trước khi
khởi động. Cấu hình đã được đối chiếu với tài liệu upstream.

Các phần cần xác nhận trên máy thật gồm: native rendering, đa màn hình, HiDPI,
hotplug, input method tiếng Việt, GPU/driver, portal và vòng đời session.
Project chưa cung cấp benchmark cho kết luận nhanh hơn KDE.

## Chạy lại trên Ubuntu/Kubuntu

Sau khi chuẩn bị dependency trong `SETUP.vi.md`:

```bash
cargo fmt --all -- --check
cargo check --workspace --locked
cargo test --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
bash scripts/tests/session-lifecycle.sh
niri validate --config packaging/config/niri.kdl
bash scripts/run-nested.sh
```

Trong phiên thử: mở nhiều tab, chuyển nhanh giữa thư mục, bật file ẩn, lọc tên,
chuyển grid/list, thử thư mục thiếu quyền và kiểm tra launcher đã cấu hình có tồn
tại. Chỉ mở những file bạn chủ động chọn trong browser.
