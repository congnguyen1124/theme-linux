use iced::widget::{Svg, svg};

#[derive(Clone, Copy)]
pub enum Icon {
    Folder,
    File,
    Back,
    Forward,
    Up,
    Refresh,
    Plus,
    Close,
    Grid,
    List,
    Home,
    Search,
    Eye,
}

pub fn icon<'a>(kind: Icon, size: f32) -> Svg<'a> {
    let body = match kind {
        Icon::Folder => {
            r##"<defs><linearGradient id="a" x1="0" y1="0" x2="1" y2="1"><stop stop-color="#8ea6ff"/><stop offset="1" stop-color="#6876e8"/></linearGradient></defs><path fill="#5866be" d="M2 7a3 3 0 0 1 3-3h5l3 3h6a3 3 0 0 1 3 3v9a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2z"/><path fill="url(#a)" d="M2 9h20v10a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2z"/>"##
        }
        Icon::File => {
            r##"<path fill="#c9cede" d="M5 2h9l5 5v13a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2z"/><path fill="#8d94ae" d="M14 2v6h5"/><path stroke="#8d94ae" d="M7 12h8M7 16h8"/>"##
        }
        Icon::Back => r#"<path d="m15 5-7 7 7 7"/>"#,
        Icon::Forward => r#"<path d="m9 5 7 7-7 7"/>"#,
        Icon::Up => r#"<path d="m5 14 7-7 7 7M12 7v14"/>"#,
        Icon::Refresh => {
            r#"<path d="M20 7v5h-5M4 17v-5h5M5.6 7A8 8 0 0 1 20 12M18.4 17A8 8 0 0 1 4 12"/>"#
        }
        Icon::Plus => r#"<path d="M12 5v14M5 12h14"/>"#,
        Icon::Close => r#"<path d="m7 7 10 10M17 7 7 17"/>"#,
        Icon::Grid => {
            r#"<rect x="3" y="3" width="7" height="7" rx="1"/><rect x="14" y="3" width="7" height="7" rx="1"/><rect x="3" y="14" width="7" height="7" rx="1"/><rect x="14" y="14" width="7" height="7" rx="1"/>"#
        }
        Icon::List => r#"<path d="M8 5h13M8 12h13M8 19h13M3 5h.5M3 12h.5M3 19h.5"/>"#,
        Icon::Home => r#"<path d="m3 10 9-7 9 7v10H3zM9 20v-7h6v7"/>"#,
        Icon::Search => r#"<circle cx="10" cy="10" r="6"/><path d="m15 15 6 6"/>"#,
        Icon::Eye => {
            r#"<path d="M2 12s4-7 10-7 10 7 10 7-4 7-10 7S2 12 2 12Z"/><circle cx="12" cy="12" r="3"/>"#
        }
    };
    let art = format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="#bec4da" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round">{body}</svg>"##
    );
    svg(svg::Handle::from_memory(art.into_bytes()))
        .width(size)
        .height(size)
}
