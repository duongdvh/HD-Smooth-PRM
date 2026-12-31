//! Everything the shell decides without asking Windows. All of it is unit-tested.
pub mod agents;
pub mod appearance;
pub mod bluetooth;
pub mod calc;
pub mod codes;
pub mod config;
pub mod context;
pub mod counters;
pub mod date;
pub mod desks;
pub mod edit;
pub mod feeds;
pub mod file_tools;
pub mod gpu;
pub mod groups;
pub mod i18n;
pub mod ics;
pub mod layout;
pub mod looks;
pub mod lunar;
pub mod lyrics;
pub mod preset;
pub mod qr;
pub mod quickadd;
pub mod release;
pub mod removal;
pub mod sampling;
pub mod search;
pub mod secrets;
pub mod shortcut;
pub mod start;
pub mod stash;
pub mod store;
pub mod tasks;
pub mod toast;
pub mod tray;
pub mod tray_menu;
pub mod usage;
pub mod workspace;

pub use smooth_shapes::{color, geom, rect, Rect};

/// The one place the product name lives.
pub const APP: &str = "Smooth PRM";
