//! Linux-facing adapters. Filesystem scans and subprocess waits are blocking;
//! invoke them on a worker, not inside the GUI's `view` or `update` method.

mod files;
mod places;
mod process;

pub use files::{absolute_path, scan_directory, scan_directory_cancellable};
pub use places::{Place, common_places, home_dir, resolve_location};
pub use process::{open_path, run_program};
