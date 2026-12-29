use cn_core::FileEntry;
use iced::widget::{
    self, Column, Row, Space, button, column, container, row, scrollable, text, text_input, tooltip,
};
use iced::{Alignment, Element, Length};

use crate::app::{FilesApp, MAX_ENTRIES, Message, ViewMode};
use crate::icons::{Icon, icon};
use crate::style;

pub fn view(app: &FilesApp) -> Element<'_, Message> {
    let tab = app.state.active();
    let nav = row![
        tool(
            Icon::Back,
            "Back · Alt+Left",
            tab.can_go_back().then_some(Message::Back)
        ),
        tool(
            Icon::Forward,
            "Forward · Alt+Right",
            tab.can_go_forward().then_some(Message::Forward)
        ),
        tool(
            Icon::Up,
            "Parent folder · Alt+Up",
            tab.path.parent().map(|_| Message::Up)
        ),
        text_input("Folder path · Ctrl+L", &app.location_text)
            .id("location")
            .on_input(Message::LocationChanged)
            .on_submit(Message::SubmitLocation)
            .padding(10)
            .size(13)
            .width(Length::Fill),
        tool(Icon::Refresh, "Refresh · F5", Some(Message::Refresh)),
    ]
    .spacing(5)
    .align_y(Alignment::Center);

    let mut tabs = Row::new().spacing(5).align_y(Alignment::Center);
    for item in app.state.tabs() {
        let selected = item.id == tab.id;
        let label = row![
            icon(Icon::Folder, 16.0),
            text(shorten(&item.label(), 17)).size(12)
        ]
        .spacing(7)
        .align_y(Alignment::Center);
        let open = button(label)
            .on_press(Message::ActivateTab(item.id))
            .padding([8, 10])
            .style(if selected { style::active } else { style::flat });
        let close = button(icon(Icon::Close, 12.0))
            .on_press_maybe((app.state.tabs().len() > 1).then_some(Message::CloseTab(item.id)))
            .padding(5)
            .style(style::flat);
        tabs = tabs
            .push(container(row![open, close].align_y(Alignment::Center)).style(style::surface));
    }
    tabs = tabs.push(tool(Icon::Plus, "New tab · Ctrl+T", Some(Message::NewTab)));
    let tabs = scrollable(tabs)
        .direction(scrollable::Direction::Horizontal(
            scrollable::Scrollbar::new(),
        ))
        .height(50);

    let header = container(column![nav, tabs].spacing(10))
        .padding([14, 18])
        .style(style::toolbar);
    let title = row![
        column![
            text(tab.label()).size(25),
            text("Your files, in one place.")
                .size(12)
                .color(style::MUTED)
        ]
        .spacing(4),
        Space::new().width(Length::Fill),
        icon(Icon::Search, 18.0),
        text_input("Filter this folder", &tab.query)
            .id("search")
            .on_input(Message::QueryChanged)
            .size(12)
            .padding(9)
            .width(205),
        mode_button(Icon::Grid, ViewMode::Grid, app.mode),
        mode_button(Icon::List, ViewMode::List, app.mode),
    ]
    .spacing(8)
    .align_y(Alignment::Center);

    let content: Element<'_, Message> = if tab.loading {
        empty(
            "Opening folder…",
            "Reading directory entries in the background.",
        )
    } else if let Some(error) = &tab.error {
        container(
            column![
                text("This folder could not be opened").size(20),
                text(error).size(13).color(style::MUTED),
                row![
                    button("Try again").on_press(Message::Refresh),
                    button("Go back").on_press_maybe(tab.can_go_back().then_some(Message::Back))
                ]
                .spacing(12),
            ]
            .spacing(14)
            .max_width(600),
        )
        .center_x(Length::Fill)
        .center_y(Length::Fill)
        .padding(30)
        .into()
    } else if app.filtered.is_empty() {
        if tab.query.is_empty() {
            empty(
                "A little room to breathe.",
                "This folder has no visible items. Use Ctrl+H to show hidden files.",
            )
        } else {
            empty(
                "No matching files",
                "Try another name. This filter searches only the current folder.",
            )
        }
    } else {
        let entries = app
            .filtered
            .iter()
            .skip(app.page * app.page_size())
            .take(app.page_size())
            .map(|index| &tab.entries[*index]);
        let items: Element<'_, Message> = match app.mode {
            ViewMode::Grid => {
                let cards: Vec<Element<'_, Message>> = entries.map(file_card).collect();
                // Wrapping uses the current window width; only a page of cards is built.
                widget::Row::with_children(cards).spacing(10).wrap().into()
            }
            ViewMode::List => {
                let heading = row![
                    text("Name")
                        .size(11)
                        .color(style::MUTED)
                        .width(Length::Fill),
                    text("Kind").size(11).color(style::MUTED).width(110),
                    text("Size").size(11).color(style::MUTED).width(90)
                ]
                .padding([8, 12]);
                let mut list = Column::new().spacing(3).push(heading);
                for entry in entries {
                    list = list.push(file_row(entry));
                }
                list.into()
            }
        };
        scrollable(container(items).padding([8, 0]).width(Length::Fill))
            .id("entries")
            .height(Length::Fill)
            .into()
    };

    let count = if tab.loading {
        "Reading…".into()
    } else {
        format!(
            "{} shown · {} loaded",
            app.filtered.len(),
            tab.entries.len()
        )
    };
    let footer = row![
        text(count).size(11).color(style::MUTED),
        Space::new().width(Length::Fill),
        button("Previous")
            .on_press_maybe((app.page > 0).then(|| Message::Page(app.page - 1)))
            .style(style::flat)
            .padding(7),
        text(format!("{} / {}", app.page + 1, app.page_count()))
            .size(11)
            .color(style::MUTED),
        button("Next")
            .on_press_maybe(
                (app.page + 1 < app.page_count()).then_some(Message::Page(app.page + 1))
            )
            .style(style::flat)
            .padding(7),
    ]
    .spacing(8)
    .align_y(Alignment::Center);

    let mut main = column![title, content].spacing(16).height(Length::Fill);
    if tab.truncated {
        main = main.push(text(format!("Partial listing: stopped at {MAX_ENTRIES} entries. Filtering covers only loaded entries.")).size(12).color(style::ACCENT));
    }
    if tab.skipped > 0 {
        main = main.push(
            text(format!("{} entries could not be inspected.", tab.skipped))
                .size(11)
                .color(style::MUTED),
        );
    }
    if let Some(notice) = &app.notice {
        main = main.push(
            container(
                row![
                    text(notice).size(12).width(Length::Fill),
                    button("Dismiss")
                        .on_press(Message::DismissNotice)
                        .style(style::flat)
                ]
                .spacing(8),
            )
            .padding(10)
            .style(style::surface),
        );
    }
    main = main.push(footer);
    column![
        header,
        row![
            sidebar(app),
            container(main)
                .padding([22, 24])
                .width(Length::Fill)
                .height(Length::Fill)
        ]
        .height(Length::Fill)
    ]
    .height(Length::Fill)
    .into()
}

fn sidebar(app: &FilesApp) -> Element<'_, Message> {
    let mut places = column![
        row![
            container(text("CN").size(17).color(style::ACCENT))
                .padding(8)
                .style(style::surface),
            text("Files").size(21)
        ]
        .spacing(10)
        .align_y(Alignment::Center),
        Space::new().height(18),
        text("FAVORITES").size(10).color(style::MUTED),
    ]
    .spacing(9);
    for (index, place) in app.places.iter().enumerate() {
        let selected = place.path == app.state.active().path;
        places = places.push(
            button(
                row![
                    icon(if index == 0 { Icon::Home } else { Icon::Folder }, 20.0),
                    text(&place.name).size(13)
                ]
                .spacing(10)
                .align_y(Alignment::Center),
            )
            .width(Length::Fill)
            .padding([10, 12])
            .on_press(Message::Navigate(place.path.clone()))
            .style(if selected { style::active } else { style::flat }),
        );
    }
    places = places.push(Space::new().height(Length::Fill));
    places = places.push(
        button(
            row![
                icon(Icon::Eye, 18.0),
                text(if app.state.active().show_hidden {
                    "Hidden files shown"
                } else {
                    "Show hidden files"
                })
                .size(11)
            ]
            .spacing(8)
            .align_y(Alignment::Center),
        )
        .on_press(Message::ToggleHidden)
        .padding([9, 5])
        .style(style::flat),
    );
    places = places.push(
        text("Click to open\nCtrl+T for another tab")
            .size(11)
            .line_height(1.6)
            .color(style::MUTED),
    );
    container(places.height(Length::Fill))
        .padding([24, 14])
        .width(205)
        .height(Length::Fill)
        .style(style::sidebar)
        .into()
}

fn file_card(entry: &FileEntry) -> Element<'_, Message> {
    let kind = if entry.is_symlink {
        "Link".into()
    } else if entry.is_dir {
        "Folder".into()
    } else {
        format_size(entry.bytes)
    };
    let card = button(
        column![
            container(icon(
                if entry.is_dir {
                    Icon::Folder
                } else {
                    Icon::File
                },
                48.0
            ))
            .padding([10, 0]),
            text(shorten(&entry.name, 18))
                .size(12)
                .align_x(Alignment::Center)
                .width(Length::Fill),
            text(kind).size(10).color(style::MUTED),
        ]
        .spacing(5)
        .align_x(Alignment::Center)
        .width(118),
    )
    .on_press(Message::ActivateEntry(entry.path.clone(), entry.is_dir))
    .padding([12, 6])
    .style(style::card);
    tooltip(
        card,
        container(text(&entry.name).size(12))
            .padding(8)
            .style(style::surface),
        tooltip::Position::Bottom,
    )
    .into()
}

fn file_row(entry: &FileEntry) -> Element<'_, Message> {
    button(
        row![
            icon(
                if entry.is_dir {
                    Icon::Folder
                } else {
                    Icon::File
                },
                22.0
            ),
            text(shorten(&entry.name, 52)).size(12).width(Length::Fill),
            text(if entry.is_symlink {
                "Link"
            } else if entry.is_dir {
                "Folder"
            } else {
                "File"
            })
            .size(11)
            .color(style::MUTED)
            .width(110),
            text(format_size(entry.bytes))
                .size(11)
                .color(style::MUTED)
                .width(90),
        ]
        .spacing(12)
        .align_y(Alignment::Center),
    )
    .on_press(Message::ActivateEntry(entry.path.clone(), entry.is_dir))
    .padding([10, 12])
    .width(Length::Fill)
    .style(style::flat)
    .into()
}

fn empty<'a>(title: &'a str, subtitle: &'a str) -> Element<'a, Message> {
    container(
        column![
            icon(Icon::Folder, 56.0),
            text(title).size(21),
            text(subtitle).size(12).color(style::MUTED)
        ]
        .spacing(16)
        .align_x(Alignment::Center),
    )
    .center_x(Length::Fill)
    .center_y(Length::Fill)
    .padding(30)
    .into()
}

fn mode_button<'a>(kind: Icon, mode: ViewMode, current: ViewMode) -> Element<'a, Message> {
    button(icon(kind, 17.0))
        .on_press(Message::SetView(mode))
        .padding(9)
        .style(if mode == current {
            style::active
        } else {
            style::flat
        })
        .into()
}

fn tool<'a>(kind: Icon, label: &'a str, message: Option<Message>) -> Element<'a, Message> {
    tooltip(
        button(icon(kind, 18.0))
            .padding(9)
            .on_press_maybe(message)
            .style(style::flat),
        container(text(label).size(11))
            .padding(7)
            .style(style::surface),
        tooltip::Position::Bottom,
    )
    .into()
}

fn shorten(value: &str, limit: usize) -> String {
    if value.chars().count() > limit {
        format!(
            "{}…",
            value
                .chars()
                .take(limit.saturating_sub(1))
                .collect::<String>()
        )
    } else {
        value.into()
    }
}

fn format_size(bytes: Option<u64>) -> String {
    let Some(bytes) = bytes else {
        return "—".into();
    };
    const KIB: f64 = 1024.0;
    if bytes < 1024 {
        format!("{bytes} B")
    } else if bytes < 1024 * 1024 {
        format!("{:.1} KiB", bytes as f64 / KIB)
    } else if bytes < 1024 * 1024 * 1024 {
        format!("{:.1} MiB", bytes as f64 / KIB.powi(2))
    } else {
        format!("{:.1} GiB", bytes as f64 / KIB.powi(3))
    }
}
