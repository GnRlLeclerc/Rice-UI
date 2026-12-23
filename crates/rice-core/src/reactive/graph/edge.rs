//! Edges of the dependency graph (from subscribers to sources)

use super::node::AsNode;
use std::rc::Rc;

/// Temporary source annotation for subscriber evaluation.
#[derive(Clone, Copy, Default)]
pub(super) struct Note {
    /// Evaluation identifier for the current subscriber being evaluated.
    /// Allows to detect stale notes, and differentiate between multiple subscribers
    /// that read the same source during a nested evaluation.
    pub eval: u64,
    /// Index of the subscriber -> source edge in the subscriber's vec of edge.
    /// Allows marking the edge as `read` during evaluation in O(1)
    pub edge_index: usize,
}

/// Edge from a subscriber to one of its sources in the dependency graph.
pub(super) struct Edge {
    /// Source reference
    pub source: Rc<dyn AsNode>,
    /// Key of the subscriber in the `subscribers` slab of the source node
    /// for O(1) removal when pruning this edge.
    pub key: usize,
    /// Version of the source node that was read when this edge was last updated.
    /// If different from the current source version, the source value has changed.
    pub version: u64,
    /// Whether this edge was read during the current evaluation of the subscriber.
    /// If not, it will get pruned after evaluation.
    pub read: bool,
    /// Previous note of the source node before the evaluation of the current subscriber.
    /// Used to restore the note after evaluation of this current subscriber.
    /// Multiple subscribers may read the same source and set their own temporary
    /// notes on it during a nested evaluation, so they need to restore the previous ones
    /// after completing their own evaluation.
    pub previous_note: Note,
}

impl Edge {
    /// Remove this edge from the subscribers list of the source
    /// it points to.
    pub fn unsubscribe(&self) {
        let mut subscribers = self.source.node().subscribers.borrow_mut();
        subscribers.remove(self.key);
    }
}
