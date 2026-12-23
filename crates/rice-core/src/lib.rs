//! Core of rice-ui. Reactive properties, UI tree, layout, input routing.

mod callback;
pub mod reactive;
pub use callback::Callback;
pub use reactive::{Property, Tracker};
pub use smol_str::SmolStr as SharedString;
pub use taffy::{self, NodeId};
