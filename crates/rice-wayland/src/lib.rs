//! Wayland platform for rice-ui

mod app;
mod convert;
mod error;
mod handlers;
mod state;
mod surface;

pub use app::App;
pub use calloop;
pub use error::{Error, Result};
pub use state::AppState;
