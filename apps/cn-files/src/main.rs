#![forbid(unsafe_code)]

mod app;
mod icons;
mod style;
mod view;

#[cfg(test)]
mod headless;

use std::path::PathBuf;

use app::FilesApp;

fn main() -> iced::Result {
    let mut start = None;
    for arg in std::env::args_os().skip(1) {
        if arg == "--help" || arg == "-h" {
            println!(
                "CN Files — native Rust file browser\n\nUsage: cn-files [DIRECTORY]\n\nCtrl+T new tab   Ctrl+W close tab   Ctrl+L location\nCtrl+F filter    Ctrl+H hidden     F5 refresh\nAlt+Left back   Alt+Right forward  Alt+Up parent\n\nClick a folder to browse; click a file to open with its default application.\nFiltering is limited to the current directory. Files are not modified by this browser."
            );
            return Ok(());
        }
        if start.replace(PathBuf::from(arg)).is_some() {
            eprintln!("Usage: cn-files [DIRECTORY]");
            std::process::exit(2);
        }
    }
    let path = start.unwrap_or_else(cn_platform::home_dir);
    let path = if path.is_absolute() {
        path
    } else {
        std::env::current_dir()
            .unwrap_or_else(|_| cn_platform::home_dir())
            .join(path)
    };

    iced::application(
        move || FilesApp::new(path.clone()),
        FilesApp::update,
        FilesApp::view,
    )
    .title(FilesApp::title)
    .theme(|_: &FilesApp| style::theme())
    .subscription(FilesApp::subscription)
    .window(iced::window::Settings {
        size: iced::Size::new(1100.0, 740.0),
        min_size: Some(iced::Size::new(760.0, 480.0)),
        platform_specific: iced::window::settings::PlatformSpecific {
            application_id: "dev.cn.Files".into(),
            ..Default::default()
        },
        ..Default::default()
    })
    .default_font(iced::Font::with_name("DejaVu Sans"))
    .run()
}
