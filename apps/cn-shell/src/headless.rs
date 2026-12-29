//! Actual shell widgets rendered offscreen, separately from Wayland surfaces.
//! This deliberately does not create or simulate a complete desktop session.
//! Run with `ICED_TEST_BACKEND=tiny-skia cargo test -p cn-shell headless:: -- --ignored`.

use std::path::PathBuf;

use iced::{Font, Settings, Size, Theme, window};
use iced_test::Simulator;

use super::{Shell, Surface, config::Config};

#[test]
#[ignore = "Explicit offscreen shell previews; requires ICED_TEST_BACKEND=tiny-skia"]
fn render_shell_widgets_offscreen() {
    assert_eq!(
        std::env::var("ICED_TEST_BACKEND").as_deref(),
        Ok("tiny-skia")
    );
    let directory = std::env::var_os("CN_PREVIEW_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/previews"));
    for (surface, name, size) in [
        (Surface::Panel, "cn-shell-panel", Size::new(1440.0, 34.0)),
        (Surface::Dock, "cn-shell-dock", Size::new(326.0, 88.0)),
        (
            Surface::Background,
            "cn-shell-background",
            Size::new(1440.0, 1000.0),
        ),
    ] {
        let mut shell = Shell::new(surface, Config::default());
        // An explicit fixture clock makes visual exports reproducible.
        shell.clock = "Mon 28 Dec  23:00".into();
        let mut ui = Simulator::with_size(
            Settings {
                default_font: Font::with_name("DejaVu Sans"),
                ..Settings::default()
            },
            size,
            shell.view(window::Id::unique()),
        );
        let frame = ui
            .snapshot(&Theme::Dark)
            .expect("Render actual shell widgets");
        let path = directory.join(name);
        assert!(frame.matches_image(&path).expect("Write shell preview PNG"));
        println!(
            "Offscreen shell widget preview: {}-tiny-skia.png [{} × {}]",
            path.display(),
            size.width * 2.0,
            size.height * 2.0
        );
    }
}
