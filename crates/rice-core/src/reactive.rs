//! Reactive state with automatic dependency tracking.
//!
//! - [`Property`] holds a value or is computed from other properties
//! - [`Tracker`] just tracks whether a property or closure that reads properties has changed

mod graph;
mod property;
#[cfg(test)]
mod tests;
mod tracker;

pub use property::Property;
pub use tracker::Tracker;
