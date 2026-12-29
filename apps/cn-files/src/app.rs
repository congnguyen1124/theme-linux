use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};

use cn_core::{DirectorySnapshot, FilesState, ListingRequest, TabId};
use cn_platform::Place;
use iced::widget::operation;
use iced::{Element, Event, Subscription, Task, keyboard};
use tokio::sync::{Semaphore, oneshot};

/// Bound work and the number of widgets; these are deliberate MVP limits.
pub const MAX_ENTRIES: usize = 10_000;
pub const GRID_PAGE_SIZE: usize = 60;
pub const LIST_PAGE_SIZE: usize = 150;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ViewMode {
    Grid,
    List,
}

#[derive(Debug, Clone)]
pub enum Message {
    Loaded(ListingRequest, Result<DirectorySnapshot, String>),
    Navigate(PathBuf),
    ActivateEntry(PathBuf, bool),
    Opened(Result<(), String>),
    LocationChanged(String),
    SubmitLocation,
    QueryChanged(String),
    ActivateTab(TabId),
    CloseTab(TabId),
    CloseActiveTab,
    NextTab,
    NewTab,
    Back,
    Forward,
    Up,
    Refresh,
    ToggleHidden,
    SetView(ViewMode),
    Page(usize),
    FocusLocation,
    FocusSearch,
    DismissNotice,
}

pub struct FilesApp {
    pub state: FilesState,
    pub places: Vec<Place>,
    pub location_text: String,
    pub mode: ViewMode,
    pub page: usize,
    pub filtered: Vec<usize>,
    pub notice: Option<String>,
    workers: Arc<Semaphore>,
    pending: HashMap<TabId, (u64, Arc<AtomicBool>)>,
}

impl FilesApp {
    pub fn new(path: PathBuf) -> (Self, Task<Message>) {
        let (state, request) = FilesState::new(path);
        let location_text = state.active().path.display().to_string();
        let mut app = Self {
            state,
            location_text,
            places: cn_platform::common_places(),
            mode: ViewMode::Grid,
            page: 0,
            filtered: Vec::new(),
            notice: None,
            workers: Arc::new(Semaphore::new(2)),
            pending: HashMap::new(),
        };
        let task = app.load(request);
        (app, task)
    }

    pub fn title(&self) -> String {
        format!("{} — CN Files", self.state.active().label())
    }

    pub fn view(&self) -> Element<'_, Message> {
        crate::view::view(self)
    }

    pub fn subscription(&self) -> Subscription<Message> {
        // listen_with sees the status too: application shortcuts remain available
        // while the location/search input has keyboard focus.
        iced::event::listen_with(|event, _, _| {
            let Event::Keyboard(keyboard::Event::KeyPressed { key, modifiers, .. }) = event else {
                return None;
            };
            if modifiers.control() && !modifiers.alt() {
                match key.as_ref() {
                    keyboard::Key::Character("t" | "T") => return Some(Message::NewTab),
                    keyboard::Key::Character("w" | "W") => return Some(Message::CloseActiveTab),
                    keyboard::Key::Character("l" | "L") => return Some(Message::FocusLocation),
                    keyboard::Key::Character("f" | "F") => return Some(Message::FocusSearch),
                    keyboard::Key::Character("h" | "H") => return Some(Message::ToggleHidden),
                    keyboard::Key::Named(keyboard::key::Named::Tab) => {
                        return Some(Message::NextTab);
                    }
                    _ => {}
                }
            }
            if modifiers.alt() {
                match key {
                    keyboard::Key::Named(keyboard::key::Named::ArrowLeft) => {
                        return Some(Message::Back);
                    }
                    keyboard::Key::Named(keyboard::key::Named::ArrowRight) => {
                        return Some(Message::Forward);
                    }
                    keyboard::Key::Named(keyboard::key::Named::ArrowUp) => {
                        return Some(Message::Up);
                    }
                    _ => {}
                }
            }
            match key {
                keyboard::Key::Named(keyboard::key::Named::F5) => Some(Message::Refresh),
                _ => None,
            }
        })
    }

    pub fn update(&mut self, message: Message) -> Task<Message> {
        let request = match message {
            Message::Loaded(request, result) => {
                if self
                    .pending
                    .get(&request.tab_id)
                    .is_some_and(|(generation, _)| *generation == request.generation)
                {
                    self.pending.remove(&request.tab_id);
                }
                if self.state.complete(&request, result) && self.state.active_id() == request.tab_id
                {
                    self.rebuild_filter();
                }
                return Task::none();
            }
            Message::Navigate(path) => self.state.navigate(path),
            Message::ActivateEntry(path, true) => self.state.navigate(path),
            Message::ActivateEntry(path, false) => {
                self.notice = None;
                return Task::perform(
                    async move {
                        on_worker("cn-file-opener", move || cn_platform::open_path(&path)).await
                    },
                    Message::Opened,
                );
            }
            Message::Opened(result) => {
                if let Err(error) = result {
                    self.notice = Some(error);
                }
                return Task::none();
            }
            Message::LocationChanged(value) => {
                self.location_text = value;
                return Task::none();
            }
            Message::SubmitLocation => {
                // Display text may contain replacement characters for non-UTF8
                // Unix names. An unchanged address must retain the real path.
                if self.location_text == self.state.active().path.to_string_lossy() {
                    self.state.refresh()
                } else {
                    match cn_platform::resolve_location(
                        &self.location_text,
                        &self.state.active().path,
                    ) {
                        Ok(path) => self.state.navigate(path),
                        Err(error) => {
                            self.notice = Some(error);
                            return Task::none();
                        }
                    }
                }
            }
            Message::QueryChanged(value) => {
                self.state.active_mut().query = value;
                self.page = 0;
                self.rebuild_filter();
                return self.reset_scroll();
            }
            Message::ActivateTab(id) => {
                self.state.activate(id);
                self.sync_location();
                self.rebuild_filter();
                return self.reset_scroll();
            }
            Message::NextTab => {
                let index = self
                    .state
                    .tabs()
                    .iter()
                    .position(|tab| tab.id == self.state.active_id())
                    .unwrap_or(0);
                let id = self.state.tabs()[(index + 1) % self.state.tabs().len()].id;
                return self.update(Message::ActivateTab(id));
            }
            Message::CloseActiveTab => {
                return self.update(Message::CloseTab(self.state.active_id()));
            }
            Message::CloseTab(id) => {
                if self.state.close_tab(id) {
                    if let Some((_, token)) = self.pending.remove(&id) {
                        token.store(true, Ordering::Relaxed);
                    }
                    self.sync_location();
                    self.rebuild_filter();
                }
                return self.reset_scroll();
            }
            Message::NewTab => Some(self.state.new_tab(self.state.active().path.clone())),
            Message::Back => self.state.back(),
            Message::Forward => self.state.forward(),
            Message::Up => self.state.up(),
            Message::Refresh => self.state.refresh(),
            Message::ToggleHidden => {
                let tab = self.state.active_mut();
                tab.show_hidden = !tab.show_hidden;
                self.page = 0;
                self.rebuild_filter();
                return self.reset_scroll();
            }
            Message::SetView(mode) => {
                self.mode = mode;
                self.page = 0;
                return self.reset_scroll();
            }
            Message::Page(page) => {
                self.page = page.min(self.page_count() - 1);
                return self.reset_scroll();
            }
            Message::FocusLocation => {
                return Task::batch([
                    operation::focus("location"),
                    operation::select_all("location"),
                ]);
            }
            Message::FocusSearch => return operation::focus("search"),
            Message::DismissNotice => {
                self.notice = None;
                return Task::none();
            }
        };
        if let Some(request) = request {
            self.sync_location();
            self.rebuild_filter();
            self.notice = None;
            Task::batch([self.load(request), self.reset_scroll()])
        } else {
            Task::none()
        }
    }

    fn sync_location(&mut self) {
        self.location_text = self.state.active().path.display().to_string();
        self.page = 0;
    }

    fn rebuild_filter(&mut self) {
        let tab = self.state.active();
        let query = tab.query.to_lowercase();
        self.filtered = tab
            .entries
            .iter()
            .enumerate()
            .filter_map(|(index, entry)| {
                ((tab.show_hidden || !entry.is_hidden())
                    && (query.is_empty() || entry.name.to_lowercase().contains(&query)))
                .then_some(index)
            })
            .collect();
        self.page = self.page.min(self.page_count() - 1);
    }

    pub fn page_size(&self) -> usize {
        match self.mode {
            ViewMode::Grid => GRID_PAGE_SIZE,
            ViewMode::List => LIST_PAGE_SIZE,
        }
    }
    pub fn page_count(&self) -> usize {
        self.filtered.len().div_ceil(self.page_size()).max(1)
    }

    fn reset_scroll(&self) -> Task<Message> {
        operation::snap_to("entries", iced::widget::scrollable::RelativeOffset::START)
    }

    fn load(&mut self, request: ListingRequest) -> Task<Message> {
        let cancelled = Arc::new(AtomicBool::new(false));
        if let Some((_, old)) = self
            .pending
            .insert(request.tab_id, (request.generation, cancelled.clone()))
        {
            old.store(true, Ordering::Relaxed);
        }
        let pool = self.workers.clone();
        Task::perform(
            async move {
                let path = request.path.clone();
                let result = async {
                    let permit = pool
                        .acquire_owned()
                        .await
                        .map_err(|error| error.to_string())?;
                    if cancelled.load(Ordering::Relaxed) {
                        return Err("Directory request cancelled".into());
                    }
                    on_worker("cn-directory-scan", move || {
                        let _permit = permit;
                        cn_platform::scan_directory_cancellable(&path, MAX_ENTRIES, &cancelled)
                    })
                    .await
                }
                .await;
                (request, result)
            },
            |(request, result)| Message::Loaded(request, result),
        )
    }
}

/// A slow mount or an external viewer must not hold Tokio's runtime shutdown
/// open. Detached OS workers are bounded by the scan semaphore; external opener
/// workers wait/reap children while this process is alive, without blocking UI.
async fn on_worker<T: Send + 'static>(
    name: &'static str,
    job: impl FnOnce() -> Result<T, String> + Send + 'static,
) -> Result<T, String> {
    let (sender, receiver) = oneshot::channel();
    std::thread::Builder::new()
        .name(name.into())
        .spawn(move || {
            let _ = sender.send(job());
        })
        .map_err(|error| format!("Cannot start {name}: {error}"))?;
    receiver
        .await
        .map_err(|error| format!("{name} stopped: {error}"))?
}

impl Drop for FilesApp {
    fn drop(&mut self) {
        for (_, token) in self.pending.values() {
            token.store(true, Ordering::Relaxed);
        }
    }
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::{ffi::OsString, os::unix::ffi::OsStringExt};

    #[test]
    fn unchanged_address_preserves_a_non_utf8_unix_path() {
        let original = PathBuf::from(OsString::from_vec(b"/tmp/cn-name-\xff".to_vec()));
        let (mut app, initial_scan) = FilesApp::new(original.clone());
        // Tasks are not polled, so the test needs no actual directory or display.
        drop(initial_scan);
        let refresh = app.update(Message::SubmitLocation);
        assert_eq!(app.state.active().path, original);
        drop(refresh);
    }
}
