//! Offscreen rendering of the real application widgets, with explicit fixture
//! data. This does not validate a Wayland session, compositor integration or GPU.
//!
//! Run intentionally, without a window server:
//! `ICED_TEST_BACKEND=tiny-skia cargo test -p cn-files headless:: -- --ignored`
//! `CN_PREVIEW_DIR` optionally chooses the directory for exported PNGs.

use std::path::{Path, PathBuf};

use cn_core::{DirectorySnapshot, FileEntry, FilesState};
use cn_platform::Place;
use iced::{Font, Settings, Size};
use iced_test::{Simulator, selector};

use crate::app::{FilesApp, Message, ViewMode};

fn settings() -> Settings {
    Settings {
        default_font: Font::with_name("DejaVu Sans"),
        ..Settings::default()
    }
}

fn fixtures(path: &Path) -> DirectorySnapshot {
    let folders = [
        "Android-TV",
        "Assets",
        "CN-Desktop",
        "Design",
        "Rust-Lab",
        "Studio-Control",
    ];
    let mut entries: Vec<FileEntry> = folders
        .iter()
        .map(|name| FileEntry {
            path: path.join(name),
            name: (*name).into(),
            is_dir: true,
            is_symlink: false,
            bytes: None,
        })
        .collect();
    entries.extend(
        [
            ("Architecture.md", 4_830),
            ("Cargo.toml", 1_240),
            ("Dock-design.svg", 9_600),
            ("README.md", 2_840),
            ("session.log", 12_900),
            (".gitignore", 96),
        ]
        .into_iter()
        .map(|(name, bytes)| FileEntry {
            path: path.join(name),
            name: name.into(),
            is_dir: false,
            is_symlink: false,
            bytes: Some(bytes),
        }),
    );
    DirectorySnapshot {
        path: path.to_owned(),
        entries,
        truncated: false,
        skipped: 0,
    }
}

fn app_with_fixtures() -> FilesApp {
    let directory = PathBuf::from("/home/cn/Projects");
    let (mut app, boot) = FilesApp::new(directory.clone());
    // No task is polled; this preview neither scans nor opens real user files.
    drop(boot);
    let (state, request) = FilesState::new(directory.clone());
    app.state = state;
    drop(app.update(Message::Loaded(request, Ok(fixtures(&directory)))));
    let projects = app.state.active_id();
    let documents = PathBuf::from("/home/cn/Documents");
    let request = app.state.new_tab(documents.clone());
    drop(app.update(Message::Loaded(request, Ok(fixtures(&documents)))));
    drop(app.update(Message::ActivateTab(projects)));
    app.places = [
        ("Home", "/home/cn"),
        ("Projects", "/home/cn/Projects"),
        ("Documents", "/home/cn/Documents"),
        ("Downloads", "/home/cn/Downloads"),
        ("Pictures", "/home/cn/Pictures"),
    ]
    .into_iter()
    .map(|(name, path)| Place {
        name: name.into(),
        path: path.into(),
    })
    .collect();
    app
}

fn require_software_backend() {
    assert_eq!(
        std::env::var("ICED_TEST_BACKEND").as_deref(),
        Ok("tiny-skia"),
        "Run with ICED_TEST_BACKEND=tiny-skia to use the offscreen software renderer"
    );
}

#[test]
#[ignore = "Explicit offscreen preview export; requires ICED_TEST_BACKEND=tiny-skia"]
fn render_offscreen_preview() {
    require_software_backend();
    let directory = std::env::var_os("CN_PREVIEW_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/previews"));
    let mut app = app_with_fixtures();
    for (mode, name) in [
        (ViewMode::Grid, "cn-files-grid"),
        (ViewMode::List, "cn-files-list"),
    ] {
        drop(app.update(Message::SetView(mode)));
        let mut ui = Simulator::with_size(settings(), Size::new(1100.0, 740.0), app.view());
        assert!(ui.find("Rust-Lab").is_ok());
        let frame = ui
            .snapshot(&crate::style::theme())
            .expect("Render real CN Files widgets");
        let path = directory.join(name);
        assert!(
            frame
                .matches_image(&path)
                .expect("Write or compare PNG preview")
        );
        println!(
            "Offscreen UI preview (fixture data): {}-tiny-skia.png [2200 × 1480]",
            path.display()
        );
    }
}

#[test]
#[ignore = "Explicit widget interaction smoke test; requires ICED_TEST_BACKEND=tiny-skia"]
fn real_widgets_filter_and_navigate() {
    require_software_backend();
    let mut app = app_with_fixtures();
    let mut ui = Simulator::with_size(settings(), Size::new(1100.0, 740.0), app.view());
    ui.click(selector::id("search"))
        .expect("Find real search input");
    ui.typewrite("rust");
    for message in ui.into_messages() {
        drop(app.update(message));
    }
    assert_eq!(app.state.active().query, "rust");
    assert_eq!(app.filtered.len(), 1);

    let mut ui = Simulator::with_size(settings(), Size::new(1100.0, 740.0), app.view());
    ui.click("Rust-Lab").expect("Click actual folder card");
    let messages: Vec<_> = ui.into_messages().collect();
    assert!(
        messages
            .iter()
            .any(|message| matches!(message, Message::ActivateEntry(_, true)))
    );
    for message in messages {
        // Navigation requests are tested; filesystem worker tasks stay unpolled.
        drop(app.update(message));
    }
    assert_eq!(
        app.state.active().path,
        PathBuf::from("/home/cn/Projects/Rust-Lab")
    );
    assert!(app.state.active().loading);
    assert!(app.state.active().can_go_back());
}
