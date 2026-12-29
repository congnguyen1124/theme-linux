# CN Desktop — build và chạy trên Ubuntu/Kubuntu

## Cần chuẩn bị

Scaffold dùng Rust, Iced 0.14.0, iced_layershell 0.19.1 và compositor niri. Cấu hình mẫu cần **niri 25.05 trở lên** vì có action Overview; floating window có từ 25.01. [Floating Windows](https://niri-wm.github.io/niri/Floating-Windows.html), [Overview](https://niri-wm.github.io/niri/Overview.html)

Cần có Rust toolchain phù hợp với `rust-toolchain.toml`, C linker/compiler, pkg-config và development libraries Wayland/xkbcommon cho build native. Driver đồ họa phải hoạt động với backend renderer trên máy. `foot` và `firefox` là launcher mặc định có thể thay trong cấu hình; `xdg-open` được dùng khi mở file bằng ứng dụng ngoài.

Kiểm tra môi trường hiện tại:

```bash
cat /etc/os-release
rustc --version
cargo --version
niri --version
command -v niri-session
command -v foot
command -v xdg-open
```

### Chuẩn bị Ubuntu/Kubuntu

Các dependency để build **hai ứng dụng Rust của project**:

```bash
sudo apt update
sudo apt install build-essential pkg-config libwayland-dev libxkbcommon-dev
```

`build-essential` cung cấp bộ compiler/linker thông dụng; `pkg-config` tìm thư viện native; hai gói `-dev` cung cấp phần Wayland và bàn phím. Đây là các tên gói của Ubuntu, không cần KDE Frameworks hoặc Qt để build project. Driver GPU/runtime đồ họa của máy vẫn cần hoạt động. [build-essential](https://packages.ubuntu.com/build-essential), [pkg-config trong metadata Ubuntu](https://packages.ubuntu.com/en/source/noble/foot), [libwayland-dev](https://packages.ubuntu.com/libwayland-dev), [libxkbcommon-dev](https://packages.ubuntu.com/libxkbcommon-dev)

Cài Rust theo [rustup chính thức](https://rustup.rs/) nếu chưa có. Khi chạy Cargo trong project, rustup dùng channel ghi trong `rust-toolchain.toml`. Không cần dùng `sudo cargo`.

Terminal mẫu và công cụ mở file ngoài ứng dụng:

```bash
sudo apt install foot xdg-utils
```

`foot` thuộc repository Universe trên Ubuntu 24.04; kiểm tra repository đang bật nếu APT không tìm thấy gói. `xdg-utils` chứa `xdg-open`. Có thể đổi terminal/browser trong TOML nếu máy đã có ứng dụng khác. [Metadata foot](https://packages.ubuntu.com/en/source/noble/foot), [danh sách file xdg-utils](https://packages.ubuntu.com/en/noble/all/xdg-utils/filelist)

**Niri là dependency riêng của phiên desktop.** Do chưa biết version Ubuntu/Kubuntu của máy, kiểm tra candidate trong repository đang cấu hình trước:

```bash
apt-cache policy niri
```

Nếu có candidate từ repository bạn đã chọn và version đáp ứng **25.05 trở lên**:

```bash
sudo apt install niri
niri --version
command -v niri-session
```

Nếu candidate là `(none)`, không tìm thấy gói hoặc version quá cũ, dùng mục [Building](https://niri-wm.github.io/niri/Getting-Started.html#building) và [Manual Installation](https://niri-wm.github.io/niri/Getting-Started.html#manual-installation) của niri. Danh sách dependency ở đó dành cho **build compositor**, lớn hơn dependency của hai ứng dụng ở trên; chọn phần tương ứng với bản Ubuntu thật của máy. Chọn stable release tương thích và dùng feature mặc định theo upstream. Không build niri bằng `--all-features`.

Khi cài niri từ source, cần cả `niri-session`, service/target cho systemd và cấu hình portal; chỉ chép binary `niri` chưa đủ cho launcher của project. Kiểm tra đường dẫn `ExecStart` trong `niri.service` khớp vị trí binary thực tế như upstream hướng dẫn. [Packaging niri](https://niri-wm.github.io/niri/Packaging-niri.html)

Bộ project không thêm PPA, không thay repository APT và không cần cài shell khác như Waybar hoặc DMS. Có thể build và thử CN Files ở bước 1 ngay cả khi chưa cài xong niri.

## 1. Build và thử file manager trước

Trong thư mục project đã giải nén:

```bash
cargo build --locked --package cn-files --package cn-shell
cargo run --locked --package cn-files -- "$HOME"
```

CN Files là ứng dụng thông thường; có thể thử độc lập trong desktop hiện tại. Việc này không đổi session đang dùng. Shell là Wayland layer-shell client nên cần compositor hỗ trợ layer-shell; chạy shell trong nested niri ở bước tiếp theo cho kết quả rõ hơn.

Để kiểm tra logic và style:

```bash
cargo fmt --all -- --check
cargo test --locked --workspace
bash scripts/tests/session-lifecycle.sh
```

Test session dùng command giả lập và thư mục tạm riêng; không gọi systemd, D-Bus hoặc compositor thật. Cần Python 3 để chạy bộ test shell này.

Nếu cargo báo lockfile cần thay đổi, trước hết kiểm tra bạn đang dùng đúng bộ source và Cargo.lock đi kèm. Không xóa lockfile chỉ để vượt qua lỗi dependency.

## 2. Chạy desktop trong một cửa sổ nested

```bash
bash scripts/run-nested.sh
```

Script kiểm tra config, build hai binary, thêm thư mục build vào PATH của process con và chạy niri với `packaging/config/niri.kdl`. Niri khởi động background, panel, dock và CN Files. Các process do niri spawn nhận socket Wayland của compositor nested.

Chế độ này không gọi `niri-session` hoặc import môi trường nested vào systemd/D-Bus. Nó vẫn chia sẻ tài khoản và user D-Bus với session hiện tại; đây là môi trường thử compositor, không phải sandbox bảo mật. Một ứng dụng có cơ chế single-instance như browser có thể tái sử dụng process đang chạy bên ngoài.

Trong cửa sổ nested, `Mod` của niri là **Alt**. Trong session độc lập, `Mod` là **Super/Windows**. Đây là hành vi mặc định của niri. [Getting Started](https://niri-wm.github.io/niri/Getting-Started.html)

| Phím theo Mod | Hành động |
|---|---|
| `Mod+E` | Mở CN Files |
| `Mod+T` | Mở terminal foot |
| `Mod+B` | Mở Firefox |
| `Mod+Space` | Bật/tắt Overview |
| `Mod+Q` | Đóng cửa sổ đang focus |
| `Mod+Shift+F` | Fullscreen cửa sổ |
| `Mod+V` | Chuyển floating/tiling |
| `Mod+Page Up / Page Down` | Chuyển workspace |
| `Mod+Shift+E` | Yêu cầu thoát, niri hiện xác nhận |

Muốn thử release build:

```bash
bash scripts/run-nested.sh --release
```

Không thêm `--session` khi tự chạy niri nested: upstream chỉ định cờ này cho phiên desktop chính vì nó cập nhật môi trường và dịch vụ session. [Niri CLI](https://github.com/niri-wm/niri/blob/main/src/cli.rs)

## 3. Cài binary cho tài khoản hiện tại

```bash
bash scripts/install-user.sh
```

Chạy **không dùng sudo**. Script build release với `--locked`, sau đó cài các file sau:

| Đích | Nội dung |
|---|---|
| `~/.local/bin/cn-files` | File manager |
| `~/.local/bin/cn-shell` | Shell layer-shell |
| `~/.local/bin/cn-desktop-session` | Launcher session |
| `~/.local/share/applications/dev.cn.Files.desktop` | Mục CN Files trong application launcher; Exec tuyệt đối được escape theo Desktop Entry |
| `~/.config/cn-desktop/niri.kdl` | Cấu hình compositor |
| `~/.config/cn-desktop/shell.toml` | Đồng hồ và dock |

Nếu đặt `XDG_CONFIG_HOME`, các cấu hình nằm dưới thư mục đó thay cho `~/.config`. File cấu hình đã tồn tại sẽ được giữ nguyên. Binary của project được cập nhật. Có thể dùng `--no-build` sau khi đã build release vào `target/release`.

Desktop entry dùng `XDG_DATA_HOME` nếu biến đó được đặt. Nó chỉ thêm launcher, không đăng ký MimeType và không gọi lệnh đổi file manager mặc định.

Đây là việc cài project; nó không thay ứng dụng mặc định, không khởi động session và không gỡ desktop cũ.

## 4. Đăng ký mục trên màn hình đăng nhập

Sau khi hoàn thành cài user:

```bash
sudo bash scripts/install-session.sh
```

Script này có phạm vi hệ thống và chỉ tạo:

- `/usr/local/bin/cn-desktop-session` — wrapper tĩnh, tìm HOME/config của user **khi đăng nhập**, không ghi HOME của root vào file.
- `/usr/share/wayland-sessions/cn-desktop.desktop` — mục CN Desktop trên display manager hỗ trợ directory này.

Đường dẫn Exec là tuyệt đối và không phụ thuộc đường dẫn thư mục source có dấu cách. Script không thay display manager hoặc default session. Sau khi đăng xuất, chọn **CN Desktop** ở màn hình đăng nhập. Nếu display manager của distro dùng directory session tùy chỉnh, cấu hình directory đó theo tài liệu của nó.

Launcher export `NIRI_CONFIG` rồi chạy `niri-session`; không truyền `--config` cho wrapper `niri-session`. Sau khi phiên kết thúc, launcher khôi phục giá trị `NIRI_CONFIG` đã thừa kế hoặc xóa override khỏi service manager, tránh ảnh hưởng phiên niri bình thường sau đó. D-Bus không có thao tác unset activation variable nên giá trị được đặt rỗng khi ban đầu không tồn tại; niri xem giá trị rỗng như không có override. Launcher từ chối chạy khi đã có session niri hoạt động. Nó giữ desktop identity `niri` để dùng integration/portal tương ứng. Niri có thể chuẩn hóa `XDG_CURRENT_DESKTOP` thành `niri` khi khởi động. [Configuration](https://niri-wm.github.io/niri/Configuration%3A-Introduction.html), [niri-session source](https://github.com/niri-wm/niri/blob/main/resources/niri-session), [D-Bus environment](https://dbus.freedesktop.org/doc/dbus-update-activation-environment.1.html)

Nếu không dùng display manager, sau khi cài đầy đủ niri và service files của distro, có thể chạy `~/.local/bin/cn-desktop-session` từ TTY bằng user thường. Không chạy launcher standalone từ một terminal trong session đồ họa đang hoạt động; dùng nested script cho tình huống đó.

## 5. Custom giao diện và dock

`shell.toml` chứa cấu hình có thể chỉnh ngay:

```toml
clock_format = "%a %d %b  %H:%M"

[[dock]]
label = "Files"
icon = "files"
program = "cn-files"
args = []

[[dock]]
label = "Terminal"
icon = "terminal"
program = "foot"
args = []
```

Nếu khai báo `[[dock]]`, danh sách đó thay các launcher mặc định. Các icon dựng sẵn là `files`, `terminal`, `browser`, `overview`. `program` và `args` được truyền riêng cho process; không phải một chuỗi shell. Ví dụ đường dẫn chứa dấu cách là một argument duy nhất; `$HOME`, `~`, dấu pipe và shell substitution không tự mở rộng trong TOML. Dùng đường dẫn tuyệt đối khi cần.

Mỗi lần sửa TOML cần khởi động lại process shell đang dùng. Chạy từ terminal để nhìn lỗi config/launcher trên stderr. Để thay màu, khoảng cách, widget hoặc wallpaper, chỉnh source trong `apps/cn-shell`; đây là mục đích của scaffold.

Thử một surface trên màn hình cụ thể:

```bash
cn-shell --surface panel --config "$HOME/.config/cn-desktop/shell.toml" --output DP-1
```

Thay `DP-1` bằng tên output thật từ `niri msg outputs`. Không khởi động thêm bản panel/dock nếu session đã có chúng, trừ khi bạn chủ động muốn thử hai bản cùng lúc.

## 6. Những phần cần tích hợp trước khi dùng hằng ngày

Bản đầu tập trung shell và quản lý thư mục. Chưa có session lock/idle lock, notification daemon, system tray, control center Wi-Fi/volume/power, mount/unmount UI hay portal do project tự triển khai. Hãy coi đây là môi trường phát triển.

Niri upstream mô tả các dịch vụ cần bổ sung tại [Important Software](https://niri-wm.github.io/niri/Important-Software.html). Có thể dùng notification daemon và authentication agent không thuộc KDE. Portal `gtk` cung cấp các chức năng cơ bản; `gnome` có thể dùng cho screencasting mà không cần GNOME Shell. Nếu không muốn Nautilus cho file chooser, cấu hình FileChooser dùng backend GTK theo hướng dẫn upstream.

NVIDIA cần kiểm tra model GPU, driver, GBM và modesetting trên distro thực tế; scaffold không tự sửa boot parameter hay driver. Xem [Niri NVIDIA](https://niri-wm.github.io/niri/Nvidia.html). Chưa có kết quả benchmark trên máy của bạn.

## 7. Gỡ project

Chạy các lệnh sau từ một session khác hoặc sau khi đã thoát CN Desktop:

```bash
bash scripts/uninstall-user.sh
sudo bash scripts/uninstall-session.sh
```

Uninstaller user chỉ xóa ba executable đã biết trong `~/.local/bin` và desktop entry có marker của project; giữ cấu hình. Muốn chủ động bỏ hai cấu hình của project, dùng `--purge-config`; thao tác này không xóa đệ quy thư mục config. Uninstaller hệ thống chỉ xóa hai file đã được đánh dấu thuộc CN Desktop. Các script không gỡ niri, Rust, driver hoặc desktop khác.
