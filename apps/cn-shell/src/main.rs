//! A real Wayland layer-shell client, with one process per surface type.
//! These are not ordinary application windows. The compositor places and
//! reserves their geometry according to the wlr-layer-shell protocol.
mod config;

#[cfg(test)]
mod headless;

use config::{Config, Launcher};
use iced::{
    Alignment, Background, Border, Color, Element, Font, Length, Shadow, Subscription, Task, Theme,
    Vector,
    widget::{button, column, container, row, space, svg, text},
};
use iced_layershell::{
    daemon,
    reexport::{Anchor, KeyboardInteractivity, Layer},
    settings::{LayerShellSettings, Settings, StartMode},
    to_layer_message,
};
use std::{env, path::PathBuf, process::Stdio, time::Duration};

const INK: Color = Color::from_rgb(0.93, 0.94, 0.99);
const MUTED: Color = Color::from_rgb(0.69, 0.71, 0.82);
const ACCENT: Color = Color::from_rgb(0.66, 0.49, 0.97);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Surface {
    Panel,
    Dock,
    Background,
}

impl Surface {
    fn parse(value: &str) -> Result<Self, String> {
        match value {
            "panel" => Ok(Self::Panel),
            "dock" => Ok(Self::Dock),
            "background" => Ok(Self::Background),
            _ => Err(format!(
                "Unknown surface {value:?}; expected panel, dock or background"
            )),
        }
    }

    fn namespace(self) -> &'static str {
        match self {
            Self::Panel => "cn-panel",
            Self::Dock => "cn-dock",
            Self::Background => "cn-background",
        }
    }
}

struct Options {
    surface: Surface,
    config: Option<PathBuf>,
    output: Option<String>,
}

fn parse_options() -> Result<Option<Options>, String> {
    let mut options = Options {
        surface: Surface::Panel,
        config: None,
        output: None,
    };
    let mut args = env::args_os().skip(1);
    while let Some(argument) = args.next() {
        match argument.to_str() {
            Some("--help" | "-h") => {
                println!(
                    "CN Desktop shell\n\n\
                     Usage: cn-shell --surface panel|dock|background [--config FILE] [--output NAME]\n\n\
                     By default, surfaces appear on all outputs, including newly connected outputs.\n\
                     Config: $XDG_CONFIG_HOME/cn-desktop/shell.toml or ~/.config/cn-desktop/shell.toml\n\
                     This program requires a Wayland compositor supporting wlr-layer-shell.\n\
                     The dock launches configured programs; it does not list running windows."
                );
                return Ok(None);
            }
            Some("--surface") => {
                let value = args.next().ok_or("--surface requires a value")?;
                options.surface = Surface::parse(value.to_str().ok_or("Invalid surface name")?)?;
            }
            Some("--config") => {
                options.config = Some(args.next().ok_or("--config requires a path")?.into());
            }
            Some("--output") => {
                options.output = Some(
                    args.next()
                        .ok_or("--output requires a name")?
                        .into_string()
                        .map_err(|_| "Invalid output name")?,
                );
            }
            _ => return Err(format!("Unknown argument {:?}; use --help", argument)),
        }
    }
    Ok(Some(options))
}

fn main() {
    if let Err(error) = run() {
        eprintln!("cn-shell: {error}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), String> {
    let Some(options) = parse_options()? else {
        return Ok(());
    };
    let config = Config::load(options.config)?;
    if env::var_os("WAYLAND_DISPLAY").is_none() {
        return Err(
            "No Wayland display. Start the CN Desktop session or run the nested-session script."
                .into(),
        );
    }
    let start_mode = options
        .output
        .map(StartMode::TargetScreen)
        .unwrap_or(StartMode::AllScreens);
    let layer_settings = layer_settings(options.surface, config.dock.len(), start_mode);
    let namespace = options.surface.namespace();
    iced_layershell::disable_clipboard();
    daemon(
        move || Shell::new(options.surface, config.clone()),
        namespace,
        Shell::update,
        Shell::view,
    )
    .settings(Settings {
        id: Some(namespace.into()),
        layer_settings,
        default_text_size: iced::Pixels(13.0),
        ..Settings::default()
    })
    .theme(|_: &Shell, _| Theme::Dark)
    .style(|_: &Shell, _: &Theme| iced::theme::Style {
        background_color: Color::TRANSPARENT,
        text_color: INK,
    })
    .subscription(Shell::subscription)
    .run()
    .map_err(|error| error.to_string())
}

fn layer_settings(surface: Surface, count: usize, start_mode: StartMode) -> LayerShellSettings {
    let mut settings = LayerShellSettings {
        keyboard_interactivity: KeyboardInteractivity::None,
        start_mode,
        ..LayerShellSettings::default()
    };
    match surface {
        Surface::Panel => {
            settings.layer = Layer::Top;
            settings.anchor = Anchor::Top | Anchor::Left | Anchor::Right;
            settings.size = Some((0, 34));
            settings.exclusive_zone = 34;
        }
        Surface::Dock => {
            settings.layer = Layer::Top;
            settings.anchor = Anchor::Bottom;
            settings.size = Some(((count as u32 * 74) + 30, 88));
            settings.margin = (0, 0, 8, 0);
            settings.exclusive_zone = 88;
        }
        Surface::Background => {
            settings.layer = Layer::Background;
            settings.anchor = Anchor::Top | Anchor::Bottom | Anchor::Left | Anchor::Right;
            settings.size = Some((0, 0));
            // A wallpaper fills the complete output, ignoring panels' reserved areas.
            settings.exclusive_zone = -1;
            settings.events_transparent = true;
        }
    }
    settings
}

struct Shell {
    surface: Surface,
    config: Config,
    clock: String,
    last_error: Option<String>,
    wallpaper: svg::Handle,
    icons: Vec<svg::Handle>,
}

#[to_layer_message(multi)]
#[derive(Debug, Clone)]
enum Message {
    Clock,
    Launch(Launcher),
    Launched(Result<(), String>),
}

impl Shell {
    fn new(surface: Surface, config: Config) -> Self {
        let icons = config
            .dock
            .iter()
            .map(|launcher| icon_handle(&launcher.icon))
            .collect();
        let clock = chrono::Local::now()
            .format(&config.clock_format)
            .to_string();
        Self {
            surface,
            config,
            clock,
            last_error: None,
            wallpaper: svg::Handle::from_memory(include_bytes!("wallpaper.svg").as_slice()),
            icons,
        }
    }

    fn subscription(&self) -> Subscription<Message> {
        if self.surface == Surface::Panel {
            // No frame loop: the clock is the only periodic work in the shell.
            iced::time::every(Duration::from_secs(30)).map(|_| Message::Clock)
        } else {
            Subscription::none()
        }
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Clock => {
                self.clock = chrono::Local::now()
                    .format(&self.config.clock_format)
                    .to_string();
            }
            Message::Launch(launcher) => {
                self.last_error = None;
                return Task::perform(launch(launcher), Message::Launched);
            }
            Message::Launched(Err(error)) => {
                eprintln!("cn-shell: {error}");
                self.last_error = Some(error);
            }
            Message::Launched(Ok(())) => {}
            // The macro adds internal layer-shell actions which the runtime
            // consumes before application messages reach this function.
            _ => {}
        }
        Task::none()
    }

    fn view(&self, _id: iced::window::Id) -> Element<'_, Message> {
        match self.surface {
            Surface::Panel => self.panel(),
            Surface::Dock => self.dock(),
            Surface::Background => svg(self.wallpaper.clone())
                .content_fit(iced::ContentFit::Cover)
                .width(Length::Fill)
                .height(Length::Fill)
                .into(),
        }
    }

    fn panel(&self) -> Element<'_, Message> {
        let brand = container(text("CN").size(11).font(Font {
            weight: iced::font::Weight::Bold,
            ..Font::DEFAULT
        }))
        .center(24)
        .style(|_| container::Style {
            background: Some(Background::Color(ACCENT)),
            text_color: Some(Color::WHITE),
            border: Border {
                radius: 7.0.into(),
                ..Border::default()
            },
            ..container::Style::default()
        });
        let files = Launcher::new("Files", "files", "cn-files", &[]);
        let overview = Launcher::new(
            "Overview",
            "overview",
            "niri",
            &["msg", "action", "toggle-overview"],
        );
        let content = row![
            brand,
            text("Desktop").size(12).font(Font {
                weight: iced::font::Weight::Bold,
                ..Font::DEFAULT
            }),
            button(text("Files").size(12))
                .on_press(Message::Launch(files))
                .padding([3, 8])
                .style(panel_button),
            button(text("Workspaces").size(12))
                .on_press(Message::Launch(overview))
                .padding([3, 8])
                .style(panel_button),
            space().width(Length::Fill),
            text(if self.last_error.is_some() {
                "Could not open app"
            } else {
                ""
            })
            .size(11)
            .color(Color::from_rgb(1.0, 0.7, 0.7)),
            text(&self.clock).size(12).color(MUTED),
        ]
        .align_y(Alignment::Center)
        .spacing(12)
        .height(Length::Fill);
        container(content)
            .padding([0, 16])
            .width(Length::Fill)
            .height(Length::Fill)
            .style(|_| container::Style {
                background: Some(Color::from_rgba(0.045, 0.047, 0.085, 0.97).into()),
                text_color: Some(INK),
                border: Border {
                    color: Color::from_rgba(1.0, 1.0, 1.0, 0.04),
                    width: 1.0,
                    ..Border::default()
                },
                ..container::Style::default()
            })
            .into()
    }

    fn dock(&self) -> Element<'_, Message> {
        let mut items = row![].align_y(Alignment::Center).spacing(4);
        for (launcher, handle) in self.config.dock.iter().zip(&self.icons) {
            let icon = container(svg(handle.clone()).width(26).height(26))
                .center(38)
                .style(move |_| container::Style {
                    background: Some(icon_background(&launcher.icon).into()),
                    border: Border {
                        radius: 12.0.into(),
                        ..Border::default()
                    },
                    ..container::Style::default()
                });
            let content = column![icon, text(&launcher.label).size(10).color(INK)]
                .spacing(4)
                .align_x(Alignment::Center);
            items = items.push(
                button(content)
                    .width(70)
                    .height(64)
                    .padding([5, 5])
                    .on_press(Message::Launch(launcher.clone()))
                    .style(dock_button),
            );
        }
        let dock = container(items)
            .padding([6, 10])
            .style(|_| container::Style {
                background: Some(Color::from_rgba(0.062, 0.064, 0.115, 0.96).into()),
                border: Border {
                    color: Color::from_rgba(0.75, 0.72, 0.96, 0.19),
                    width: 1.0,
                    radius: 22.0.into(),
                },
                shadow: Shadow {
                    color: Color::from_rgba(0.0, 0.0, 0.0, 0.3),
                    offset: Vector::new(0.0, 2.0),
                    blur_radius: 7.0,
                },
                ..container::Style::default()
            });
        let mut content = column![dock].align_x(Alignment::Center).spacing(1);
        if self.last_error.is_some() {
            content = content.push(
                text("Could not open app — see session log")
                    .size(9)
                    .color(Color::from_rgb(1.0, 0.7, 0.7)),
            );
        }
        container(content)
            .center_x(Length::Fill)
            .align_y(Alignment::Center)
            .height(Length::Fill)
            .into()
    }
}

fn panel_button(_theme: &Theme, status: button::Status) -> button::Style {
    let hover = matches!(status, button::Status::Hovered | button::Status::Pressed);
    button::Style {
        background: hover.then_some(Color::from_rgba(0.8, 0.7, 1.0, 0.10).into()),
        text_color: INK,
        border: Border {
            radius: 6.0.into(),
            ..Border::default()
        },
        ..button::Style::default()
    }
}

fn dock_button(_theme: &Theme, status: button::Status) -> button::Style {
    let hover = matches!(status, button::Status::Hovered | button::Status::Pressed);
    button::Style {
        background: hover.then_some(Color::from_rgba(0.8, 0.7, 1.0, 0.12).into()),
        text_color: INK,
        border: Border {
            radius: 14.0.into(),
            ..Border::default()
        },
        ..button::Style::default()
    }
}

fn icon_background(name: &str) -> Color {
    match name {
        "files" => Color::from_rgb(0.31, 0.40, 0.80),
        "terminal" => Color::from_rgb(0.16, 0.19, 0.27),
        "browser" => Color::from_rgb(0.45, 0.28, 0.66),
        _ => Color::from_rgb(0.28, 0.24, 0.42),
    }
}

fn icon_handle(name: &str) -> svg::Handle {
    let bytes: &[u8] = match name {
        "files" => include_bytes!("icons/files.svg"),
        "terminal" => include_bytes!("icons/terminal.svg"),
        "browser" => include_bytes!("icons/browser.svg"),
        _ => include_bytes!("icons/overview.svg"),
    };
    svg::Handle::from_memory(bytes)
}

async fn launch(launcher: Launcher) -> Result<(), String> {
    let mut program = PathBuf::from(&launcher.program);
    // `cargo run` need not put the target directory on PATH. Installed builds
    // also use this sibling lookup, so Files launches the matching build.
    if launcher.program == "cn-files"
        && let Ok(executable) = env::current_exe()
        && let Some(directory) = executable.parent()
    {
        let sibling = directory.join("cn-files");
        if sibling.is_file() {
            program = sibling;
        }
    }
    // argv is passed directly. There is no shell, expansion, interpolation,
    // splitting on spaces or interpretation of desktop-file Exec fields.
    let status = tokio::process::Command::new(&program)
        .args(&launcher.args)
        .stdin(Stdio::null())
        .status()
        .await
        .map_err(|error| {
            format!(
                "Cannot launch {} ({}) : {error}",
                launcher.label,
                program.display()
            )
        })?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("{} exited with {status}", launcher.label))
    }
}
