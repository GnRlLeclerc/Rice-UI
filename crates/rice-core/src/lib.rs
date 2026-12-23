//! Core of rice-ui. Reactive properties, UI tree, layout, input routing.

mod callback;
pub mod reactive;
mod ui;

pub use callback::Callback;
pub use reactive::{Property, Tracker};
pub use smol_str::SmolStr as SharedString;
pub use taffy::{self, NodeId};
pub use ui::Ui;
pub use ui::elements::{self, Element, MeasureContext, PaintContext};
pub use ui::input;
pub use ui::layer::{Anchor, KeyboardMode, Layer, LayerConfig, LayerLevel, Margins};
pub use ui::surface::SurfaceId;
