use std::cell::Cell;
use std::rc::{Rc, Weak};

use super::{Dependent, with_current};

/// Property tracker that does not compute any value (for layout, painting, surface config...)
pub struct Tracker(Rc<TrackerInner>);

struct TrackerInner {
    dirty: Cell<bool>,
}

impl Dependent for TrackerInner {
    fn mark_dirty(&self) {
        self.dirty.set(true);
    }
}

impl Default for Tracker {
    fn default() -> Self {
        Self::new()
    }
}

impl Tracker {
    pub fn new() -> Self {
        Self(Rc::new(TrackerInner {
            dirty: Cell::new(true),
        }))
    }

    pub fn is_dirty(&self) -> bool {
        self.0.dirty.get()
    }

    pub fn mark_dirty(&self) {
        self.0.dirty.set(true);
    }

    /// Track all properties read in the closure `f`
    pub fn track<R>(&self, f: impl FnOnce() -> R) -> R {
        self.0.dirty.set(false);
        with_current(Rc::downgrade(&self.0) as Weak<dyn Dependent>, f)
    }
}
