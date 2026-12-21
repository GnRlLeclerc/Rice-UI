//! Wayland platform for rice-ui

mod app;
mod error;
mod event;
mod handlers;
mod state;
mod surface;

pub use app::App;
pub use error::{Error, Result};
pub use event::{Event, Key, MouseButton};
pub use surface::{Frame, LayerSurfaceOptions, SurfaceContent};

pub use smithay_client_toolkit::seat::keyboard::Keysym;
pub use smithay_client_toolkit::shell::wlr_layer::{Anchor, KeyboardInteractivity, Layer};
