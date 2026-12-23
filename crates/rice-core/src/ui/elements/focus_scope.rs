use crate::input::{KeyEvent, KeyState};
use crate::{Callback, Element, Property};

/// Receives keyboard input when focused (by a click, or as the surface's first focusable element).
#[derive(Default)]
pub struct FocusScope {
    pub focused: Property<bool>,
    /// Pressed or repeated keys. Return `true` if handled, otherwise the key goes to the parent.
    pub key_pressed: Callback<KeyEvent, bool>,
    pub key_released: Callback<KeyEvent, bool>,
}

impl FocusScope {
    pub fn new() -> Self {
        Self::default()
    }
}

impl Element for FocusScope {
    fn accepts_focus(&self) -> bool {
        true
    }

    fn focus_changed(&self, focused: bool) {
        self.focused.set(focused);
    }

    fn key_event(&self, event: &KeyEvent) -> bool {
        match event.state {
            KeyState::Pressed | KeyState::Repeated => self.key_pressed.call(event.clone()),
            KeyState::Released => self.key_released.call(event.clone()),
        }
    }
}
