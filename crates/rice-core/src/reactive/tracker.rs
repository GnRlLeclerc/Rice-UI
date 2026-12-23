use std::rc::Rc;

use super::graph::{Node, evaluate};

/// Property tracker that does not compute any value (for layout, painting, surface config...)
pub struct Tracker(Rc<Node>);

impl Default for Tracker {
    fn default() -> Self {
        Self::new()
    }
}

impl Tracker {
    /// Starts dirty, as nothing was tracked yet.
    pub fn new() -> Self {
        let tracker = Self(Rc::default());
        tracker.mark_dirty();
        tracker
    }

    /// May re-evaluate bindings read by the last `track`, to see if their value really changed.
    pub fn is_dirty(&self) -> bool {
        self.0.is_stale()
    }

    pub fn mark_dirty(&self) {
        self.0.mark_dirty();
    }

    /// Track all properties read in the closure `f`
    pub fn track<R>(&self, f: impl FnOnce() -> R) -> R {
        evaluate(self.0.clone(), f)
    }
}
