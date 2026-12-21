use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

use super::{Dependent, Dependents, with_current};

/// Reactive value that can be computed from other properties.
pub struct Property<T>(Rc<PropertyInner<T>>);

struct PropertyInner<T> {
    value: RefCell<T>,
    binding: RefCell<Option<Box<dyn Fn() -> T>>>,
    /// Whether the value must be re-evaluated before the next read.
    dirty: Cell<bool>,
    /// True while the binding runs to detect binding loops.
    evaluating: Cell<bool>,
    dependents: Dependents,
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
            value: RefCell::new(value),
            binding: RefCell::new(None),
            dirty: Cell::new(false),
            evaluating: Cell::new(false),
            dependents: Dependents::default(),
        }))
    }

    /// Read the value (evaluates the binding first if needed)
    pub fn get(&self) -> T {
        self.0.dependents.register_current();
        self.0.evaluate_if_dirty();
        self.0.value.borrow().clone()
    }

    /// Manually set a value and remove the current binding if there is one.
    pub fn set(&self, value: T) {
        self.0.binding.take();
        self.0.dirty.set(false);
        if *self.0.value.borrow() != value {
            *self.0.value.borrow_mut() = value;
            self.0.dependents.notify();
        }
    }

    #[cfg(test)]
    pub(super) fn dependent_count(&self) -> usize {
        self.0.dependents.len()
    }

    /// Set a binding (compute this property from other properties)
    pub fn set_binding(&self, f: impl Fn() -> T + 'static) {
        *self.0.binding.borrow_mut() = Some(Box::new(f));
        self.0.dirty.set(true);
        self.0.dependents.notify();
    }
}

impl<T: 'static> PropertyInner<T> {
    fn evaluate_if_dirty(self: &Rc<Self>) {
        if !self.dirty.get() {
            return;
        }
        assert!(
            !self.evaluating.replace(true),
            "binding loop: a binding depends on its own value"
        );
        let binding = self.binding.borrow();
        let binding = binding.as_ref().expect("dirty properties have a binding");
        let value = with_current(Rc::downgrade(self) as Weak<dyn Dependent>, binding);
        *self.value.borrow_mut() = value;
        self.evaluating.set(false);
        self.dirty.set(false);
    }
}

impl<T> Dependent for PropertyInner<T> {
    fn mark_dirty(&self) {
        // Stale dependency without a binding anymore (pending removal from the dependents list)
        if self.binding.borrow().is_none() {
            return;
        }
        // Notify if not already dirty
        if !self.dirty.replace(true) {
            self.dependents.notify();
        }
    }
}
