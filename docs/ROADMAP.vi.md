# CN Desktop — lộ trình phát triển

## Điểm bắt đầu

Scaffold cung cấp shell layer-shell thật và file manager Rust. Nó là nền để xây desktop độc lập với KDE, chưa có đủ chức năng của một desktop environment dùng hằng ngày. Niri phụ trách compositor; các tính năng bên dưới nên phát triển theo từng mốc có thể kiểm chứng.

Không gắn cam kết số tuần cố định: thời gian phụ thuộc kinh nghiệm Rust/Wayland, số màn hình, driver, yêu cầu accessibility và mức hoàn thiện mong muốn. Ưu tiên đầu tiên là làm file manager và session hoạt động đúng trên máy của bạn.

## Mốc A — củng cố file manager

| Việc | Tiêu chí hoàn thành |
|---|---|
| Tab thư mục | Mỗi tab có history/filter riêng; đóng tab không nhận lại request cũ |
| Thư mục lớn | Giới hạn hoặc streaming được thông báo rõ; scroll không khựng; bộ nhớ có mức trần |
| Điều hướng bàn phím | Focus và shortcut dễ dự đoán; không nuốt phím khi đang nhập tên/path |
| Đọc metadata | File biến mất, broken symlink, thiếu quyền và tên không phải UTF-8 đều xử lý được |
| Tính năng file thật | Copy/move/rename/trash có tiến độ, lỗi rõ và quyết định conflict; trước mắt không xóa vĩnh viễn |
| Thumbnail | Tạo ở worker, cache có giới hạn và hủy khi đổi thư mục |

Copy/move không nên là một hàm `fs::copy` gọi trực tiếp từ event click. Cần job model, trạng thái tiến độ, cancel, xử lý ghi đè và phục hồi khi một phần công việc thất bại. Với trash, dùng Trash specification thay vì tự chuyển mọi file vào một directory cố định. [Freedesktop Trash specification](https://specifications.freedesktop.org/trash-spec/latest/)

## Mốc B — dock thành taskbar thực tế

Dock hiện tại khởi chạy command. Mốc tiếp theo thêm adapter niri IPC:

1. Kết nối `$NIRI_SOCKET` và yêu cầu event stream.
2. Lấy snapshot ban đầu của windows/workspaces.
3. Cập nhật khi mở/đóng/focus/đổi title.
4. Nhóm theo `app_id`; ánh xạ với desktop entry để tìm tên/icon.
5. Bấm app đang chạy thì focus cửa sổ; nhiều cửa sổ thì hiện lựa chọn.
6. Ngắt kết nối phải hiện trạng thái mất kết nối và reconnect có backoff.

Niri IPC được thiết kế cho bars/indicators theo event. Ưu tiên JSON thay vì parse output cho người đọc; chấp nhận field/event mới để tránh hỏng sau nâng cấp. [Niri IPC](https://niri-wm.github.io/niri/IPC.html)

Giữ protocol model trong module riêng. `WindowRepository` là abstraction hợp lý lúc có nhu cầu thay niri; không đưa JSON IPC trực tiếp vào widget.

## Mốc C — system integration

| Chức năng | Hướng tích hợp |
|---|---|
| Ứng dụng đã cài | Desktop Entry spec, icon theme và danh sách launcher |
| Notifications | D-Bus notification service với đúng một owner trong session |
| System tray | StatusNotifierItem/Watcher và dbusmenu |
| Âm thanh | PipeWire/WirePlumber qua adapter có state thực |
| Mạng | NetworkManager D-Bus; trạng thái thiết bị và kết nối thực |
| Nguồn/pin | UPower/logind và policy hệ thống |
| Removable storage | UDisks2; xác thực qua Polkit khi cần |
| File chooser/screencast | XDG desktop portals phù hợp session niri |
| IME và accessibility | Kiểm tra gõ tiếng Việt, focus keyboard, screen reader và scaling |

Không vẽ chỉ số Wi-Fi, pin hoặc âm lượng giả như dữ liệu thiết bị. Nếu adapter chưa có, ẩn tính năng hoặc ghi rõ trạng thái chưa được hỗ trợ. [Niri Important Software](https://niri-wm.github.io/niri/Important-Software.html), [XDG Desktop Portal](https://flatpak.github.io/xdg-desktop-portal/)

## Mốc D — vận hành session

Mỗi surface chạy như một service có restart và log riêng. Chỉ enable service khi vòng đời compositor/session đã rõ; tránh một service nền tiếp tục chạy trên socket Wayland của session cũ. Thêm cấu hình multi-monitor, mixed DPI, hotplug, resume và cơ chế khôi phục shell sau lỗi.

Tích hợp client session-lock đúng protocol và idle lock trước khi xem đây là desktop cá nhân dùng thường xuyên. Một overlay tối màu hoặc cửa sổ fullscreen không cung cấp bảo đảm của session lock. Không bổ sung shortcut lock trỏ tới command chưa được cài/kiểm chứng.

Global menu giống macOS là một dự án riêng: cần ứng dụng xuất menu và shell đọc giao thức menu tương ứng. Không thể lấy menu của mọi ứng dụng chỉ bằng layer-shell. Nên bắt đầu với menu của chính CN Files.

## Mốc E — đo hiệu năng

Đo trên release build với cùng phần cứng, driver, tần số quét, dữ liệu và cấu hình hiệu ứng. Các chỉ số có ích:

- CPU và bộ nhớ khi desktop idle.
- Thời gian mở CN Files, thời gian hiện entry đầu và thời gian tải xong.
- Thời gian phản hồi khi đổi tab liên tiếp vào thư mục chậm.
- Frame time khi scroll danh sách lớn và khi đổi output/scale.
- Giới hạn cache và công việc nền khi nhiều tab cùng mở.

Chỉ so sánh với desktop khác khi workload tương đương. Tắt blur hoặc dùng Rust không tự chứng minh ứng dụng nhanh hơn.

## Mốc F — compositor riêng, nếu có lý do rõ ràng

Chỉ chọn bước này khi niri thực sự giới hạn mô hình tương tác mong muốn. Smithay là thư viện xây compositor Rust, không phải GUI toolkit hay một chế độ build của shell. Bắt đầu từ sample nested, kiểm tra protocol và input trước DRM/session thật. [Smithay getting started](https://github.com/Smithay/smithay/blob/master/GETTING_STARTED.md)

Giữ CN Files và CN Shell là Wayland clients để thay compositor mà không đổi logic tab, thao tác file và layout widget. Đó là lý do scaffold không nhúng một compositor chưa hoàn thiện vào GUI ngay từ đầu.
