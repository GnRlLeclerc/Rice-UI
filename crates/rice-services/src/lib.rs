//! What the system tells the UI, as properties.
//!
//! Create each service once, and share its properties with the whole app.

mod clock;

pub use clock::Clock;
pub use jiff;
