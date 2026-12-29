# Tài liệu nguồn

Đối chiếu khi tạo scaffold: 28-12-2026. Liên kết `main`, `master` và `latest` có thể tiếp tục thay đổi; version dependency dùng để build nằm ở Cargo.toml/Cargo.lock của project.

## Linux desktop và protocol

| Nguồn gốc | Nội dung dùng để thiết kế |
|---|---|
| [Wayland architecture](https://wayland.freedesktop.org/architecture.html) | Vai trò client, compositor, input và rendering |
| [Layer shell protocol](https://gitlab.freedesktop.org/wlroots/wlr-protocols/-/blob/master/unstable/wlr-layer-shell-unstable-v1.xml) | Layer, anchor, exclusive zone và keyboard interactivity; upstream có thể dùng cơ chế chống bot |
| [SCTK simple layer example](https://github.com/Smithay/client-toolkit/blob/master/examples/simple_layer.rs) | Ví dụ client tạo layer surface thật |
| [Desktop Entry specification](https://specifications.freedesktop.org/desktop-entry-spec/latest/) | Định dạng desktop entry và command/argument |
| [Desktop Entry Exec](https://specifications.freedesktop.org/desktop-entry/latest/exec-variables.html) | Escape executable path qua hai lớp string/argument; không dùng shell quoting |
| [D-Bus activation environment](https://dbus.freedesktop.org/doc/dbus-update-activation-environment.1.html) | Không có unset; dùng NIRI_CONFIG rỗng khi dọn override của session |
| [systemctl environment commands](https://www.freedesktop.org/software/systemd/man/latest/systemctl.html) | Nhận diện environment do session import và khôi phục override |
| [dinitctl](https://davmac.org/projects/dinit/man-pages-html/dinitctl.8.html) | Nhánh setenv/unsetenv trên dinit |
| [Trash specification](https://specifications.freedesktop.org/trash-spec/latest/) | Thiết kế trash cho roadmap thao tác file |
| [XDG Desktop Portal](https://flatpak.github.io/xdg-desktop-portal/) | API portal giữa ứng dụng và desktop |

## Niri

| Nguồn gốc | Nội dung dùng để thiết kế |
|---|---|
| [Repository chính thức](https://github.com/niri-wm/niri) | Compositor Rust/Smithay được dùng lại |
| [Getting Started](https://niri-wm.github.io/niri/Getting-Started.html) | Cài, chạy nested, chạy session và dependencies |
| [Building và Manual Installation](https://niri-wm.github.io/niri/Getting-Started.html#building) | Build niri khi repository Ubuntu không có candidate phù hợp; cần service files, không chỉ binary |
| [Packaging niri](https://niri-wm.github.io/niri/Packaging-niri.html) | Các file session, service, portal và vị trí cài |
| [Configuration Introduction](https://niri-wm.github.io/niri/Configuration%3A-Introduction.html) | File config riêng và NIRI_CONFIG |
| [Window Rules](https://niri-wm.github.io/niri/Configuration%3A-Window-Rules.html) | Floating default, geometry corner radius, clip-to-geometry |
| [Floating Windows](https://niri-wm.github.io/niri/Floating-Windows.html) | Hành vi floating layout, có từ 25.01 |
| [Overview](https://niri-wm.github.io/niri/Overview.html) | Overview có từ 25.05 |
| [Layer-Shell Components](https://niri-wm.github.io/niri/Layer%E2%80%90Shell-Components.html) | Thứ tự Top/Overlay với fullscreen và focus |
| [IPC](https://niri-wm.github.io/niri/IPC.html) | Event stream, Unix socket, JSON và tương thích |
| [Important Software](https://niri-wm.github.io/niri/Important-Software.html) | Portals, notifications, authentication agent, Xwayland |
| [Nvidia](https://niri-wm.github.io/niri/Nvidia.html) | Driver và các vấn đề cần kiểm tra trên NVIDIA |
| [niri-session source](https://github.com/niri-wm/niri/blob/main/resources/niri-session) | Quản lý môi trường và systemd/dinit session |
| [niri.service source](https://github.com/niri-wm/niri/blob/main/resources/niri.service) | Service chạy niri --session |
| [CLI source](https://github.com/niri-wm/niri/blob/main/src/cli.rs) | Không dùng --session cho compositor nested |
| [Default config](https://github.com/niri-wm/niri/blob/main/resources/default-config.kdl) | Cú pháp binds, quit confirmation và spawn |
| [Session desktop entry](https://github.com/niri-wm/niri/blob/main/resources/niri.desktop) | Dạng entry và desktop identity |

## Rust UI

| Nguồn gốc | Nội dung dùng để thiết kế |
|---|---|
| [Iced](https://github.com/iced-rs/iced) | State/Message/Update/View, wgpu và tiny-skia |
| [Iced 0.14.0](https://docs.rs/iced/0.14.0/iced/) | API version được pin |
| [iced_layershell 0.19.1](https://docs.rs/iced_layershell/0.19.1/iced_layershell/) | Runtime layer-shell cho Iced |
| [iced_layershell upstream](https://github.com/waycrate/exwlshelleventloop) | Ví dụ và maintenance notes |
| [Smithay](https://github.com/Smithay/smithay) | Tùy chọn xây compositor riêng trong tương lai |

## Package metadata đã đối chiếu

- [Ubuntu build-essential](https://packages.ubuntu.com/build-essential)
- [Ubuntu libwayland-dev](https://packages.ubuntu.com/libwayland-dev)
- [Ubuntu libxkbcommon-dev](https://packages.ubuntu.com/libxkbcommon-dev)
- [Ubuntu foot và build metadata pkg-config](https://packages.ubuntu.com/en/source/noble/foot)
- [Ubuntu xdg-utils và xdg-open](https://packages.ubuntu.com/en/noble/all/xdg-utils/filelist)
- [Arch niri](https://archlinux.org/packages/extra/x86_64/niri/)
- [Arch foot](https://archlinux.org/packages/extra/x86_64/foot/)
- [Arch Wayland](https://archlinux.org/packages/extra/x86_64/wayland/)
- [Arch libxkbcommon](https://archlinux.org/packages/extra/x86_64/libxkbcommon/)

Không có benchmark trên phần cứng người dùng trong bộ source này. Các quyết định hiệu năng được ghi là mục tiêu thiết kế hoặc hạng mục đo kiểm, không phải số liệu đã chứng minh.
