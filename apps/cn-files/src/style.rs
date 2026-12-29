use iced::widget::{button, container};
use iced::{Background, Border, Color, Shadow, Theme, Vector};

pub const BG: Color = Color::from_rgb(0.065, 0.075, 0.11);
pub const SURFACE: Color = Color::from_rgb(0.10, 0.115, 0.16);
pub const SIDEBAR: Color = Color::from_rgb(0.08, 0.09, 0.135);
pub const LINE: Color = Color::from_rgb(0.18, 0.19, 0.26);
pub const TEXT: Color = Color::from_rgb(0.92, 0.93, 0.98);
pub const MUTED: Color = Color::from_rgb(0.58, 0.62, 0.72);
pub const ACCENT: Color = Color::from_rgb(0.65, 0.52, 1.0);

pub fn theme() -> Theme {
    Theme::custom(
        "CN Midnight",
        iced::theme::Palette {
            background: BG,
            text: TEXT,
            primary: ACCENT,
            success: Color::from_rgb(0.35, 0.8, 0.66),
            warning: Color::from_rgb(0.95, 0.75, 0.36),
            danger: Color::from_rgb(0.97, 0.42, 0.49),
        },
    )
}

pub fn surface(_: &Theme) -> container::Style {
    container::Style {
        background: Some(SURFACE.into()),
        text_color: Some(TEXT),
        border: Border {
            color: LINE,
            width: 1.0,
            radius: 12.0.into(),
        },
        ..Default::default()
    }
}

pub fn sidebar(_: &Theme) -> container::Style {
    container::Style {
        background: Some(SIDEBAR.into()),
        text_color: Some(TEXT),
        ..Default::default()
    }
}

pub fn toolbar(_: &Theme) -> container::Style {
    container::Style {
        background: Some(SURFACE.into()),
        text_color: Some(TEXT),
        ..Default::default()
    }
}

pub fn flat(_: &Theme, status: button::Status) -> button::Style {
    let color = match status {
        button::Status::Hovered => Color::from_rgb(0.17, 0.18, 0.25),
        button::Status::Pressed => Color::from_rgb(0.22, 0.20, 0.34),
        _ => Color::TRANSPARENT,
    };
    button::Style {
        background: Some(color.into()),
        text_color: if matches!(status, button::Status::Disabled) {
            MUTED.scale_alpha(0.45)
        } else {
            TEXT
        },
        border: Border {
            radius: 8.0.into(),
            ..Default::default()
        },
        ..Default::default()
    }
}

pub fn active(theme: &Theme, status: button::Status) -> button::Style {
    let mut s = flat(theme, status);
    s.background = Some(Background::Color(Color::from_rgb(0.24, 0.19, 0.37)));
    s.text_color = Color::from_rgb(0.85, 0.79, 1.0);
    s
}

pub fn card(theme: &Theme, status: button::Status) -> button::Style {
    let mut s = flat(theme, status);
    if matches!(status, button::Status::Hovered | button::Status::Pressed) {
        s.border = Border {
            color: ACCENT.scale_alpha(0.4),
            width: 1.0,
            radius: 12.0.into(),
        };
        s.shadow = Shadow {
            color: Color::BLACK.scale_alpha(0.1),
            offset: Vector::new(0.0, 2.0),
            blur_radius: 8.0,
        };
    } else {
        s.border.radius = 12.0.into();
    }
    s
}
