//! Reactive state with automatic dependency tracking.
//!
//! - [`Property`] holds a value or is computed from other properties
//! - [`Tracker`] just tracks whether a property or closure that reads properties has changed
//! - [`Callback`] handles events

mod callback;
mod property;
#[cfg(test)]
mod tests;
mod tracker;

pub use callback::Callback;
pub use property::Property;
pub use tracker::Tracker;

use std::cell::RefCell;
use std::rc::Weak;

/// Something that depends on properties: a binding, or a [`Tracker`].
trait Dependent {
    fn mark_dirty(&self);
}

thread_local! {
    /// Track the dependent being evaluated for registration by properties
    static CURRENT: RefCell<Option<Weak<dyn Dependent>>> = const { RefCell::new(None) };
}

/// Runs `f` with `dependent` as the current dependent.
fn with_current<R>(dependent: Weak<dyn Dependent>, f: impl FnOnce() -> R) -> R {
    /// Drop guard to restore the previous dependent even on panics
    struct Restore(Option<Weak<dyn Dependent>>);

    impl Drop for Restore {
        fn drop(&mut self) {
            CURRENT.set(self.0.take());
        }
    }

    let _restore = Restore(CURRENT.replace(Some(dependent)));
    f()
}

/// The dependents of a property (who will be notified when it changes).
#[derive(Default)]
struct Dependents(RefCell<Vec<Weak<dyn Dependent>>>);

impl Dependents {
    fn register_current(&self) {
        CURRENT.with_borrow(|current| {
            let Some(current) = current else {
                return;
            };
            let mut list = self.0.borrow_mut();
            // Drop dependents that no longer exist
            list.retain(|d| d.strong_count() > 0);
            if !list.iter().any(|d| d.ptr_eq(current)) {
                list.push(current.clone());
            }
        });
    }

    #[cfg(test)]
    fn len(&self) -> usize {
        self.0.borrow().len()
    }

    fn notify(&self) {
        for dependent in self.0.take() {
            if let Some(dependent) = dependent.upgrade() {
                dependent.mark_dirty();
            }
        }
    }
}
