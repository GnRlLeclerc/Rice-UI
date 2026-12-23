use std::cell::{Cell, RefCell};
use std::rc::Rc;

use super::graph::{AsNode, Node, evaluate, subscribe};

/// Reactive value that can be computed from other properties.
pub struct Property<T>(Rc<PropertyInner<T>>);

struct PropertyInner<T> {
    node: Node,
    value: RefCell<T>,
    /// Optional closure that computes the value of this property.
    /// May involve reading other properties which will be tracked as dependencies.
    binding: RefCell<Option<Box<dyn Fn() -> T>>>,
    /// True while the binding runs to detect binding loops.
    evaluating: Cell<bool>,
}

impl<T> Clone for Property<T> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}

impl<T: Clone + PartialEq + Default + 'static> Default for Property<T> {
    fn default() -> Self {
        Self::new(T::default())
    }
}

impl<T: Clone + PartialEq + 'static> Property<T> {
    pub fn new(value: T) -> Self {
        Self(Rc::new(PropertyInner {
            node: Node::default(),
            value: RefCell::new(value),
            binding: RefCell::new(None),
            evaluating: Cell::new(false),
        }))
    }

    /// Read the value (evaluates the binding first if needed)
    pub fn get(&self) -> T {
        subscribe(self.0.clone());
        self.0.value.borrow().clone()
    }

    /// Manually set a value and remove the current binding if there is one.
    pub fn set(&self, value: T) {
        self.0.binding.take();
        self.0.node.detach();
        if self.0.store(value) {
            self.0.node.notify();
        }
    }

    #[cfg(test)]
    pub(super) fn subscriber_keys(&self) -> Vec<usize> {
        self.0.node.subscriber_keys()
    }

    /// Set a binding (compute this property from other properties)
    pub fn set_binding(&self, f: impl Fn() -> T + 'static) {
        *self.0.binding.borrow_mut() = Some(Box::new(f));
        self.0.node.mark_dirty();
    }
}

impl<T: PartialEq> PropertyInner<T> {
    /// Stores a value, and returns whether it changed.
    fn store(&self, value: T) -> bool {
        let changed = *self.value.borrow() != value;
        if changed {
            *self.value.borrow_mut() = value;
            self.node.increment_version();
        }
        changed
    }
}

impl<T: PartialEq + 'static> AsNode for PropertyInner<T> {
    fn node(&self) -> &Node {
        &self.node
    }

    /// Re-evaluates the binding if needed.
    fn update(self: Rc<Self>) -> u64 {
        assert!(
            !self.evaluating.get(),
            "binding loop: a binding depends on its own value"
        );
        if self.node.is_stale() {
            let binding = self.binding.borrow();
            let binding = binding.as_ref().expect("stale properties have a binding");
            self.evaluating.set(true);
            let value = evaluate(self.clone(), binding);
            self.evaluating.set(false);
            self.store(value);
        }
        self.node.version()
    }
}
