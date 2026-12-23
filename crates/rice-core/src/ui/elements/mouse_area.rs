use crate::input::{MouseButton, PointerEvent};
use crate::{Callback, Element, Property};

/// Tracks the pointer over its area: hover, press and clicks.
#[derive(Default)]
pub struct MouseArea {
    pub hovered: Property<bool>,
    pub pressed: Property<bool>,
    /// Pressed and released inside the area.
    pub clicked: Callback<MouseButton>,
}

impl MouseArea {
    pub fn new() -> Self {
        Self::default()
    }
}

impl Element for MouseArea {
    fn pointer_event(&self, event: &PointerEvent) -> bool {
        match *event {
            PointerEvent::Entered => self.hovered.set(true),
            PointerEvent::Left => self.hovered.set(false),
            PointerEvent::Pressed { .. } => self.pressed.set(true),
            PointerEvent::Released { button, inside, .. } => {
                self.pressed.set(false);
                if inside {
                    self.clicked.call(button);
                }
            }
            PointerEvent::Canceled => self.pressed.set(false),
            PointerEvent::Moved(_) | PointerEvent::Scrolled { .. } => return false,
        }
        true
    }
}
