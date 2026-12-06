//! macOS integration: event tap, input sources, synthetic input, selection, permissions.

pub mod hotkey;
mod inject;
mod input_source;
pub mod permissions;
mod selection;
mod service;
mod tap;

pub use service::{Event, Listener, Service, ServiceError};
