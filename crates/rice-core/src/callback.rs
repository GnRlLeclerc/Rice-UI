use std::cell::RefCell;
use std::rc::Rc;

/// User-defined callback slot (on click, on change, etc.)
pub struct Callback<A = (), R = ()>(Rc<RefCell<Option<Handler<A, R>>>>);

type Handler<A, R> = Box<dyn Fn(A) -> R>;

impl<A, R> Clone for Callback<A, R> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}

impl<A, R> Default for Callback<A, R> {
    fn default() -> Self {
        Self(Rc::default())
    }
}

impl<A, R: Default> Callback<A, R> {
    /// Set and replace the handler closure.
    pub fn on(&self, handler: impl Fn(A) -> R + 'static) {
        *self.0.borrow_mut() = Some(Box::new(handler));
    }

    /// Call the handler or returns the default value if there is none.
    pub fn call(&self, args: A) -> R {
        match &*self.0.borrow() {
            Some(handler) => handler(args),
            None => R::default(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Callback;

    #[test]
    fn callback() {
        let clicked: Callback<u32, bool> = Callback::default();
        assert!(!clicked.call(1));
        clicked.on(|n| n > 0);
        assert!(clicked.call(1));
    }
}
