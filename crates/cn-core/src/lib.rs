//! File-manager state without a GUI, Wayland connection, or filesystem side effects.
//!
//! Issue a [`ListingRequest`] on navigation, scan on a worker, and pass the result
//! to [`FilesState::complete`]. Each tab has its own request generation so a slow
//! response cannot replace a more recent directory or resurrect a closed tab.

use std::path::{Path, PathBuf};

pub type TabId = u64;

/// Keep the real path separate from the lossy display name. In particular, never
/// reconstruct a Unix filename from the text drawn in the UI.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileEntry {
    pub path: PathBuf,
    pub name: String,
    pub is_dir: bool,
    pub is_symlink: bool,
    pub bytes: Option<u64>,
}

impl FileEntry {
    pub fn is_hidden(&self) -> bool {
        self.name.starts_with('.')
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DirectorySnapshot {
    pub path: PathBuf,
    pub entries: Vec<FileEntry>,
    /// The scanner reached its enumeration limit. This is a partial listing,
    /// not a guarantee that the alphabetically first entries were selected.
    pub truncated: bool,
    /// Entries that disappeared or could not be inspected individually.
    pub skipped: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListingRequest {
    pub tab_id: TabId,
    pub generation: u64,
    pub path: PathBuf,
}

#[derive(Debug, Clone)]
pub struct Tab {
    pub id: TabId,
    /// Change the location through `FilesState::navigate`, not by assigning it.
    pub path: PathBuf,
    pub entries: Vec<FileEntry>,
    pub query: String,
    pub show_hidden: bool,
    pub loading: bool,
    pub error: Option<String>,
    pub truncated: bool,
    pub skipped: usize,
    back: Vec<PathBuf>,
    forward: Vec<PathBuf>,
    generation: u64,
}

impl Tab {
    fn new(id: TabId, path: PathBuf) -> Self {
        Self {
            id,
            path,
            entries: Vec::new(),
            query: String::new(),
            show_hidden: false,
            loading: false,
            error: None,
            truncated: false,
            skipped: 0,
            back: Vec::new(),
            forward: Vec::new(),
            generation: 0,
        }
    }

    pub fn can_go_back(&self) -> bool {
        !self.back.is_empty()
    }

    pub fn can_go_forward(&self) -> bool {
        !self.forward.is_empty()
    }

    pub fn label(&self) -> String {
        self.path
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .filter(|name| !name.is_empty())
            .unwrap_or_else(|| self.path.display().to_string())
    }

    /// Filtering is local to the already-scanned directory; it is not recursive
    /// indexing or full-disk search. Callers should paginate or virtualize results.
    pub fn visible_entries(&self) -> impl Iterator<Item = &FileEntry> {
        let query = self.query.to_lowercase();
        self.entries.iter().filter(move |entry| {
            (self.show_hidden || !entry.is_hidden())
                && (query.is_empty() || entry.name.to_lowercase().contains(&query))
        })
    }

    fn issue_request(&mut self) -> ListingRequest {
        self.generation = self
            .generation
            .checked_add(1)
            .expect("directory request generation exhausted");
        self.entries.clear();
        self.loading = true;
        self.error = None;
        self.truncated = false;
        self.skipped = 0;
        ListingRequest {
            tab_id: self.id,
            generation: self.generation,
            path: self.path.clone(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct FilesState {
    tabs: Vec<Tab>,
    active_id: TabId,
    next_tab_id: TabId,
}

impl FilesState {
    pub fn new(path: impl Into<PathBuf>) -> (Self, ListingRequest) {
        let mut tab = Tab::new(1, path.into());
        let request = tab.issue_request();
        (
            Self {
                tabs: vec![tab],
                active_id: 1,
                next_tab_id: 2,
            },
            request,
        )
    }

    pub fn active_id(&self) -> TabId {
        self.active_id
    }

    pub fn active(&self) -> &Tab {
        self.tabs
            .iter()
            .find(|tab| tab.id == self.active_id)
            .expect("FilesState always has an active tab")
    }

    pub fn active_mut(&mut self) -> &mut Tab {
        self.tabs
            .iter_mut()
            .find(|tab| tab.id == self.active_id)
            .expect("FilesState always has an active tab")
    }

    pub fn tabs(&self) -> &[Tab] {
        &self.tabs
    }

    pub fn activate(&mut self, id: TabId) -> bool {
        if self.tabs.iter().any(|tab| tab.id == id) {
            self.active_id = id;
            true
        } else {
            false
        }
    }

    pub fn new_tab(&mut self, path: impl Into<PathBuf>) -> ListingRequest {
        let id = self.next_tab_id;
        self.next_tab_id = self.next_tab_id.checked_add(1).expect("tab IDs exhausted");
        let mut tab = Tab::new(id, path.into());
        let request = tab.issue_request();
        self.tabs.push(tab);
        self.active_id = id;
        request
    }

    /// Refuse to close the final tab. Closing a non-active tab preserves focus.
    pub fn close_tab(&mut self, id: TabId) -> bool {
        if self.tabs.len() == 1 {
            return false;
        }
        let Some(index) = self.tabs.iter().position(|tab| tab.id == id) else {
            return false;
        };
        self.tabs.remove(index);
        if self.active_id == id {
            self.active_id = self.tabs[index.min(self.tabs.len() - 1)].id;
        }
        true
    }

    /// Commit the requested location immediately. A failed scan is shown at that
    /// location with an error; Back still returns to the previous directory.
    pub fn navigate(&mut self, path: impl Into<PathBuf>) -> Option<ListingRequest> {
        let path = path.into();
        let tab = self.active_mut();
        if path != tab.path {
            tab.back.push(std::mem::replace(&mut tab.path, path));
            tab.forward.clear();
            tab.query.clear();
        }
        Some(tab.issue_request())
    }

    pub fn back(&mut self) -> Option<ListingRequest> {
        let tab = self.active_mut();
        let path = tab.back.pop()?;
        tab.forward.push(std::mem::replace(&mut tab.path, path));
        tab.query.clear();
        Some(tab.issue_request())
    }

    pub fn forward(&mut self) -> Option<ListingRequest> {
        let tab = self.active_mut();
        let path = tab.forward.pop()?;
        tab.back.push(std::mem::replace(&mut tab.path, path));
        tab.query.clear();
        Some(tab.issue_request())
    }

    pub fn up(&mut self) -> Option<ListingRequest> {
        let parent = self.active().path.parent()?.to_path_buf();
        if parent.as_os_str().is_empty() {
            return None;
        }
        self.navigate(parent)
    }

    pub fn refresh(&mut self) -> Option<ListingRequest> {
        Some(self.active_mut().issue_request())
    }

    /// Apply only the latest outstanding request for its original tab. Results
    /// may update a background tab, but never change which tab is selected.
    pub fn complete(
        &mut self,
        request: &ListingRequest,
        result: Result<DirectorySnapshot, String>,
    ) -> bool {
        let Some(tab) = self.tabs.iter_mut().find(|tab| tab.id == request.tab_id) else {
            return false;
        };
        if tab.generation != request.generation || tab.path != request.path || !tab.loading {
            return false;
        }
        if let Ok(snapshot) = &result
            && snapshot.path != request.path
        {
            return false;
        }
        tab.loading = false;
        match result {
            Ok(snapshot) => {
                tab.entries = snapshot.entries;
                tab.truncated = snapshot.truncated;
                tab.skipped = snapshot.skipped;
                tab.error = None;
            }
            Err(error) => {
                tab.entries.clear();
                tab.error = Some(error);
            }
        }
        true
    }
}

/// Presentation helper only: actual filesystem operations always use `PathBuf`.
pub fn display_path(path: &Path) -> String {
    path.to_string_lossy().into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn snapshot(request: &ListingRequest, name: &str) -> DirectorySnapshot {
        DirectorySnapshot {
            path: request.path.clone(),
            entries: vec![FileEntry {
                path: request.path.join(name),
                name: name.to_string(),
                is_dir: false,
                is_symlink: false,
                bytes: Some(7),
            }],
            truncated: false,
            skipped: 0,
        }
    }

    #[test]
    fn late_listing_cannot_overwrite_a_newer_location() {
        let (mut state, old) = FilesState::new("/home/demo");
        let new = state.navigate("/tmp").unwrap();
        assert!(!state.complete(&old, Ok(snapshot(&old, "old"))));
        assert!(state.active().loading);
        assert!(state.complete(&new, Ok(snapshot(&new, "new"))));
        assert_eq!(state.active().entries[0].name, "new");
    }

    #[test]
    fn refreshing_same_path_still_rejects_old_request_and_duplicate_completion() {
        let (mut state, old) = FilesState::new("/tmp");
        let fresh = state.refresh().unwrap();
        assert!(!state.complete(&old, Err("old failure".to_string())));
        assert!(state.complete(&fresh, Ok(snapshot(&fresh, "fresh"))));
        assert!(!state.complete(&fresh, Err("duplicate".to_string())));
        assert_eq!(state.active().entries[0].name, "fresh");
    }

    #[test]
    fn closing_tab_drops_its_results_and_never_reuses_its_id() {
        let (mut state, first) = FilesState::new("/one");
        let second = state.new_tab("/two");
        assert!(state.close_tab(second.tab_id));
        let third = state.new_tab("/three");
        assert_ne!(second.tab_id, third.tab_id);
        assert!(!state.complete(&second, Ok(snapshot(&second, "discard"))));
        assert!(state.complete(&first, Ok(snapshot(&first, "background"))));
        assert_eq!(state.active_id(), third.tab_id);
        assert!(state.close_tab(first.tab_id));
        assert!(!state.close_tab(third.tab_id));
        assert_eq!(state.tabs().len(), 1);
    }

    #[test]
    fn navigation_branches_clear_forward_history_and_tabs_keep_separate_filters() {
        let (mut state, first) = FilesState::new("/one");
        state.active_mut().show_hidden = true;
        state.navigate("/two");
        state.navigate("/three");
        state.back();
        assert_eq!(state.active().path, PathBuf::from("/two"));
        assert!(state.active().can_go_forward());
        state.navigate("/branch");
        assert!(!state.active().can_go_forward());
        assert!(state.active().show_hidden);
        state.active_mut().query = "work".to_string();
        state.new_tab("/other");
        assert!(!state.active().show_hidden);
        assert_eq!(state.active().query, "");
        state.activate(first.tab_id);
        assert_eq!(state.active().query, "work");
        state.back();
        assert_eq!(state.active().path, PathBuf::from("/two"));
        assert_eq!(state.active().query, "");
    }

    #[test]
    fn malformed_result_does_not_replace_tab_and_failed_navigation_can_go_back() {
        let (mut state, _) = FilesState::new("/home/demo");
        let request = state.navigate("/unreadable").unwrap();
        let mut wrong = snapshot(&request, "wrong");
        wrong.path = PathBuf::from("/different");
        assert!(!state.complete(&request, Ok(wrong)));
        assert!(state.active().loading);
        assert!(state.complete(&request, Err("Permission denied".to_string())));
        assert_eq!(state.active().path, PathBuf::from("/unreadable"));
        assert_eq!(state.active().error.as_deref(), Some("Permission denied"));
        state.back();
        assert_eq!(state.active().path, PathBuf::from("/home/demo"));
        assert_eq!(state.active().error, None);
    }

    #[test]
    fn root_has_no_parent_and_hidden_search_is_per_tab() {
        let (mut state, request) = FilesState::new("/");
        assert!(state.up().is_none());
        assert!(state.complete(&request, Ok(snapshot(&request, ".Secret"))));
        state.active_mut().query = "SECRET".to_string();
        assert_eq!(state.active().visible_entries().count(), 0);
        state.active_mut().show_hidden = true;
        assert_eq!(state.active().visible_entries().count(), 1);
    }
}
