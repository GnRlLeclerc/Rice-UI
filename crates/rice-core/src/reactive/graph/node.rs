//! Nodes of the dependency graph

use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

use super::edge::{Edge, Note};
use slab::Slab;

/// Node in the dependency graph
#[derive(Default)]
pub struct Node {
    /// Staleness status of the node
    pub(super) status: Cell<Status>,
    /// Value change marker (bumped when the value changes)
    pub(super) version: Cell<u64>,
    /// List of nodes whose values depend on this one's
    pub(super) subscribers: RefCell<Slab<Weak<dyn AsNode>>>,
    /// Parents of this node in reading order
    pub(super) sources: RefCell<Vec<Edge>>,
    /// Temporary note for O(1) operations during node evaluation
    pub(super) note: Cell<Note>,
}

/// Evaluation status of a node (whether its value needs to be recomputed or not)
#[derive(Clone, Copy, Default, PartialEq)]
pub(super) enum Status {
    /// Nothing changed
    #[default]
    Clean,
    /// A source might have changed, check all sources and mark dirty if one of them did.
    Check,
    /// Must re-evaluate. Possible situation after processing a `Check` status.
    /// Useful when the value did not change because of changing sources,
    /// but because it was manually set to something else.
    Dirty,
}

/// Anything that contains a [`Node`] (computed property, source property, tracker...)
pub trait AsNode {
    /// Returns the node
    fn node(&self) -> &Node;
    /// Update the value if needed and return the current version.
    fn update(self: Rc<Self>) -> u64;
}

impl Node {
    pub fn version(&self) -> u64 {
        self.version.get()
    }

    pub fn increment_version(&self) {
        self.version.set(self.version.get() + 1);
    }

    /// Returns whether the node must re-evaluate.
    /// If in Check status, will re-evaluate the sources to determine this.
    /// This does not recompute the value of the node,
    /// it only checks whether it will be necessary to do so.
    pub fn is_stale(&self) -> bool {
        if self.status.get() == Status::Check {
            // See whether at least one source has changed version since the last evaluation.
            let changed = (self.sources.borrow().iter())
                .any(|edge| edge.source.clone().update() != edge.version);
            self.status.set(match changed {
                true => Status::Dirty,
                false => Status::Clean,
            });
        }
        self.status.get() == Status::Dirty
    }

    /// Forces the next evaluation
    pub fn mark_dirty(&self) {
        self.status.set(Status::Dirty);
        self.notify();
    }

    /// Notify subscribers that the value of this node might have changed.
    /// Recursively marks all children as `Check` for `Clean` children.
    pub fn notify(&self) {
        for (_, subscriber) in self.subscribers.borrow().iter() {
            if let Some(subscriber) = subscriber.upgrade() {
                let node = subscriber.node();
                if node.status.get() == Status::Clean {
                    node.status.set(Status::Check);
                    node.notify();
                }
            }
        }
    }

    /// Unsubscribe from every source.
    /// Used when the node is dropped or the value is manually set.
    pub fn detach(&self) {
        self.status.set(Status::Clean);
        for edge in self.sources.take() {
            edge.unsubscribe();
        }
    }

    #[cfg(test)]
    pub fn subscriber_keys(&self) -> Vec<usize> {
        let subscribers = self.subscribers.borrow();
        subscribers.iter().map(|(key, _)| key).collect()
    }
}

impl Drop for Node {
    fn drop(&mut self) {
        self.detach();
    }
}

/// A node without a value, for trackers.
impl AsNode for Node {
    fn node(&self) -> &Node {
        self
    }

    /// Blanket implementation (no update)
    fn update(self: Rc<Self>) -> u64 {
        self.version.get()
    }
}
