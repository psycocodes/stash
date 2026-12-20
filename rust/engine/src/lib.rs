//! Download engine: link extraction, deterministic commands, site extractors, format selection,
//! resumable downloads and a persistent job queue. Shared by Android, Linux and Windows.
//! No yt-dlp, Python or remote service is involved; everything runs on the device.

pub mod command;
pub mod dash;
pub mod download;
pub mod engine;
pub mod extract;
pub mod finalize;
pub mod hls;
pub mod http;
pub mod jobs;
pub mod links;
pub mod model;
pub mod persist;
pub mod rules;
pub mod select;
pub mod storage;
pub mod vault;

pub use engine::Engine;
pub use jobs::{Job, Kind, State};
pub use model::{Mode, Options};
pub use select::Caps;

pub const VERSION: &str = env!("CARGO_PKG_VERSION");
