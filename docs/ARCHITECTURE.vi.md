# CN Desktop — kiến trúc và phạm vi

## Mục tiêu

CN Desktop là bộ khung cho một desktop Linux riêng: giao diện viết bằng Rust, có panel, dock, nền desktop và trình duyệt file riêng. Phiên đăng nhập của project dùng **niri**, không cần KWin, Plasma, Dolphin hay KDE Frameworks. Niri là compositor có sẵn; project này chưa tự viết compositor. [Niri upstream](https://github.com/niri-wm/niri)

Kiến trúc này tách rõ ba việc: hiển thị và quản lý cửa sổ; giao diện desktop; thao tác với file. Một ứng dụng fullscreen nhìn giống desktop chưa đủ để quản lý các cửa sổ Linux khác. Shell trong project tạo surface Wayland layer-shell thật; file manager là ứng dụng với cửa sổ bình thường. [Wayland architecture](https://wayland.freedesktop.org/architecture.html)

```mermaid
flowchart TD
    Session["CN Desktop session"] --> Compositor["niri compositor"]
    Compositor --> Shell["CN Shell: panel, dock, background"]
    Compositor --> Files["CN Files: tab thư mục"]
    Compositor --> Apps["Ứng dụng Linux khác"]
    Shell --> Services["Dịch vụ hệ thống qua D-Bus"]
    Files --> Storage["Filesystem và ứng dụng mở file"]
```

Kết nối từ shell tới các dịch vụ D-Bus trong sơ đồ là hướng mở rộng. Bản scaffold hiện tại chưa có bộ điều khiển Wi-Fi, âm thanh, Bluetooth hay nguồn điện.

## Các phần trong workspace

| Đường dẫn | Trách nhiệm |
|---|---|
| `apps/cn-files` | Cửa sổ file manager; chuyển tương tác người dùng thành thay đổi state và công việc nền |
| `apps/cn-shell` | Panel, dock, wallpaper bằng Iced và iced_layershell |
| `crates/cn-core` | Model thư mục/tab, lịch sử điều hướng và quy tắc nhận kết quả tải; không phụ thuộc GUI |
| `crates/cn-platform` | Đọc thư mục thật, tìm các vị trí thường dùng, gọi ứng dụng ngoài |
| `packaging/config` | Cấu hình mẫu niri và shell |
| `packaging/session` | Launcher và entry cho màn hình đăng nhập |
| `scripts` | Build, chạy nested, cài đặt và gỡ đúng các file của project |

Nếu quen Clean Architecture trên Android, có thể xem `cn-core` là phần domain, `cn-platform` là các adapter hệ điều hành, còn `apps/*` giữ presentation và điểm khởi tạo. Không cần tạo interface cho mọi struct; chỉ thêm abstraction khi thực sự có hơn một backend hoặc cần tách side effect.

## CN Shell dùng những surface nào?

| Chế độ | Namespace | Layer | Vai trò |
|---|---|---|---|
| `background` | `cn-background` | Background | Vẽ nền desktop; không nhận pointer để tránh chặn tương tác |
| `panel` | `cn-panel` | Top | Thanh trên cùng và đồng hồ; không giành keyboard focus |
| `dock` | `cn-dock` | Top | Các nút chạy ứng dụng từ cấu hình; không giành keyboard focus |

Mỗi chế độ là một process. Mặc định shell yêu cầu surface trên các output; có thể dùng `--output DP-1` để chọn màn hình cụ thể. Quản lý thêm/bớt output được giao cho runtime layer-shell; vẫn cần kiểm tra hotplug và scale trên phần cứng thật.

Exclusive zone yêu cầu compositor chừa chỗ cho panel/dock. Đây là khác biệt chức năng với việc vẽ một thanh ở dưới cửa sổ thông thường. Trong niri, Top layer nằm dưới ứng dụng fullscreen và nằm trên Overview. Một launcher dạng overlay sau này nên dùng Overlay layer để xuất hiện cả khi ứng dụng fullscreen. [Niri layer-shell components](https://niri-wm.github.io/niri/Layer%E2%80%90Shell-Components.html)

Dock hiện **chỉ là launcher**: bấm Files chạy `cn-files`, Terminal chạy `foot`, Browser chạy `firefox`, Overview gọi action của niri. Chưa có danh sách mọi cửa sổ đang mở, biểu tượng đang chạy, minimize hay focus lại cửa sổ theo app. Các tab trong CN Files là tab thư mục nội bộ, không phải taskbar cửa sổ toàn hệ thống.

## Luồng dữ liệu của file manager

Một tab giữ đường dẫn, lịch sử back/forward, bộ lọc và request đang chờ. Khi điều hướng, phần UI gửi yêu cầu đọc thư mục ra worker. Kết quả chỉ được áp dụng nếu vẫn thuộc tab và thế hệ request đang chờ. Vì vậy kết quả cũ từ một thư mục chậm không được ghi đè lên thư mục vừa mở.

Tên hiển thị không được dùng để dựng lại đường dẫn thao tác. `PathBuf` gốc vẫn được giữ, kể cả khi tên Unix không phải UTF-8. Lỗi quyền truy cập, thư mục bị xóa và các entry không thể đọc phải trở thành trạng thái hiển thị; không được làm crash cả ứng dụng.

Giới hạn số entry là cơ chế giữ bản MVP có thể phản hồi. Nếu đạt giới hạn, danh sách là **một phần**, không phải toàn bộ thư mục. Những phiên bản sau cần streaming, phân trang/virtualization, ưu tiên metadata đang nhìn thấy và index riêng cho tìm kiếm lớn.

## Vì sao chọn Rust và Iced?

Rust giúp kiểm soát cấp phát, ownership và luồng công việc; không có garbage collector bắt buộc. Tuy nhiên UI nhanh hay không còn phụ thuộc độ phức tạp layout, I/O, số entry, cache, GPU, driver và cách repaint. Không có benchmark nào trong scaffold chứng minh nó nhanh hơn KDE.

Iced tổ chức UI theo State, Message, Update và View. Cách này dễ liên hệ với luồng state một chiều trong Compose/MVI. Iced có renderer wgpu và phương án software tiny-skia; có renderer GPU không đồng nghĩa mọi máy đều render bằng GPU trong mọi cấu hình. [Iced](https://github.com/iced-rs/iced)

Version Iced và iced_layershell được pin ở manifest; Cargo.lock giữ dependency graph đã resolve. Nâng version nên là thay đổi riêng kèm build và thử native surface, vì integration giữa runtime và protocol có thể thay đổi. [iced_layershell](https://docs.rs/iced_layershell/0.19.1/iced_layershell/)

## Tối ưu đúng chỗ

Đo trước khi tối ưu: thời gian từ click tới frame đầu, thời gian hiện entry đầu tiên, bộ nhớ với thư mục lớn, CPU khi idle, thời gian khởi động và frame time khi kéo cửa sổ. Dùng release build trên máy mục tiêu.

Các nguyên tắc cho phần phát triển tiếp:

- Đọc file, tạo thumbnail và thao tác mạng ở worker; UI chỉ nhận kết quả.
- Hủy hoặc bỏ kết quả không còn cần; không tạo worker vô hạn theo số lần click.
- Cache icon/thumbnail có giới hạn; không giải mã cùng ảnh mỗi lần repaint.
- Render nội dung đang nhìn thấy khi danh sách lớn.
- Không repaint liên tục wallpaper tĩnh; đồng hồ không cần tick mỗi frame.
- Tách process để lỗi file manager không làm sập compositor.

## Ranh giới độc lập với KDE

Session không khởi động hay gọi KWin/Plasma/Dolphin. Các dịch vụ như D-Bus, logind/seat management, PipeWire, NetworkManager và portal là thành phần Linux có thể dùng độc lập. Một hệ thống có code shell bằng Rust vẫn sử dụng graphics driver và thư viện hệ thống viết bằng các ngôn ngữ khác.

`xdg-open` mở file bằng ứng dụng mặc định của người dùng. Nếu hệ thống hiện đặt một ứng dụng KDE làm mặc định, nó vẫn có thể được mở; đó là cấu hình MIME của máy, không phải dependency bắt buộc của CN Desktop. Muốn một môi trường hoàn toàn không chạy ứng dụng KDE, chọn các ứng dụng mặc định phù hợp trong hệ thống mục tiêu.

## Nếu sau này muốn tự viết compositor

Smithay cung cấp các thành phần để xây compositor Rust; nó không phải compositor hoàn chỉnh cài vào là dùng. Công việc thêm gồm input/focus, output, resize, scale, clipboard, drag-and-drop, protocol, Xwayland, session lock và quản lý tài nguyên GPU. Nên giữ shell/file manager độc lập qua Wayland để sau này thay niri bằng compositor riêng mà không phải viết lại domain file manager. [Smithay](https://github.com/Smithay/smithay)
