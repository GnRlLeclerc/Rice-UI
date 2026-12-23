//! Node evaluation and dependency subscription

use super::edge::{Edge, Note};
use super::node::{AsNode, Status};
use std::cell::{Cell, RefCell};
use std::rc::Rc;

/// Metadata of the current node whose value is being computed
struct Eval {
    /// Reference to the node being computed
    subscriber: Rc<dyn AsNode>,
    /// Evaluation identifier for the current subscriber.
    /// Allows to track the access to sources across evaluations of nested subscribers.
    eval: u64,
}

thread_local! {
    /// Metadata relative to the current subscriber being evaluated
    /// (changes along nested evaluations of subscribers).
    static CURRENT: RefCell<Option<Eval>> = const { RefCell::new(None) };
    /// Tracks the next evaluation identifier for uniqueness across nested evals.
    static NEXT_EVAL: Cell<u64> = const { Cell::new(1) };
}

/// Evaluate a subscriber using the provided closure.
/// It registers the sources that are read during the evaluation
/// and prune the edges pointing to sources that were not read this time.
pub fn evaluate<R>(subscriber: Rc<dyn AsNode>, f: impl FnOnce() -> R) -> R {
    /// Drop guard to restore the outer evaluation even on panics
    struct Restore(Option<Eval>);

    impl Drop for Restore {
        fn drop(&mut self) {
            CURRENT.set(self.0.take());
        }
    }

    let node = subscriber.node();
    let eval = NEXT_EVAL.replace(NEXT_EVAL.get() + 1); // unique eval id
    node.status.set(Status::Clean);

    // 1. Prepare sources by adding temporary notes and marking them as unread.
    for (edge_index, edge) in node.sources.borrow_mut().iter_mut().enumerate() {
        edge.read = false;
        edge.previous_note = edge.source.node().note.replace(Note { eval, edge_index });
    }

    // 2. Evaluate the subscriber's closure.
    // Source nodes that are involved will call `subscribe` to register themselves as sources.
    let result = {
        let subscriber = subscriber.clone();
        let _restore = Restore(CURRENT.replace(Some(Eval { subscriber, eval })));
        f()
    };

    // 3. Prune unread edges and restore previous notes
    node.sources.borrow_mut().retain(|edge| {
        edge.source.node().note.set(edge.previous_note);
        if !edge.read {
            edge.unsubscribe();
        }
        edge.read
    });
    result
}

/// Update the source node and make the current subscriber subscribe to it.
/// It updates the version of the edge if it already exists,
/// and creates the edge if it does not exist yet.
pub fn subscribe(source: Rc<dyn AsNode>) {
    // Update source
    let version = source.clone().update();

    CURRENT.with_borrow(|current| {
        let Some(Eval { subscriber, eval }) = current else {
            return;
        };

        let mut edges = subscriber.node().sources.borrow_mut();
        let node = source.node();
        let note = node.note.get();

        // Update the edge if it already exists (eval id points to the current subscriber)
        if note.eval == *eval {
            edges[note.edge_index].version = version;
            edges[note.edge_index].read = true;
            return;
        }

        // Add the edge if it does not exist yet (stale note was not set during preparation)
        let key = (node.subscribers.borrow_mut()).insert(Rc::downgrade(subscriber));
        let edge_index = edges.len();
        let saved_note = node.note.replace(Note {
            eval: *eval,
            edge_index,
        });
        edges.push(Edge {
            source: source.clone(),
            key,
            version,
            read: true,
            previous_note: saved_note,
        });
    });
}
