//! Rendering for rice-ui: anyrender backends + parley text.
//!
//! Everything is drawn through [`anyrender::PaintScene`], so the same paint code
//! works on the CPU backend (today) and the GPU backends (later).

pub mod cpu;
pub mod text;

pub use anyrender::{self, PaintScene};
pub use dpi;
pub use kurbo;
pub use parley;
pub use peniko;
