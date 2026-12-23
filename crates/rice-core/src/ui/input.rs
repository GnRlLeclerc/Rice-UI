//! Input events:
//! - [`Event`] is emitted by the wayland platform for a single surface.
//! - [`PointerEvent`] and [`KeyEvent`] are what elements receive.

pub(super) mod keyboard;
pub(super) mod pointer;

use rice_render::kurbo::Point;
pub use xkeysym::Keysym;

use crate::SharedString;

/// Surface-level input event sent by the platform.
/// Positions are in logical pixels and relative to the surface's top-left corner.
#[derive(Debug, Clone)]
pub enum Event {
    PointerMoved(Point),
    PointerLeft,
    PointerPressed {
        position: Point,
        button: MouseButton,
    },
    PointerReleased {
        position: Point,
        button: MouseButton,
    },
    Scrolled {
        position: Point,
        dx: f64,
        dy: f64,
    },
    KeyboardEntered,
    KeyboardLeft,
    Key(KeyEvent),
}

/// Pointer event for an element.
/// Positions are relative to the element's top-left corner.
#[derive(Debug, Clone)]
pub enum PointerEvent {
    Entered,
    Left,
    Moved(Point),
    Pressed {
        position: Point,
        button: MouseButton,
    },
    /// Sent to the element that accepted the press, wherever the pointer is.
    Released {
        position: Point,
        button: MouseButton,
        inside: bool,
    },
    /// Sent instead of `Released` if the release was missed
    /// (e.g. the surface was hidden during a press).
    Canceled,
    Scrolled {
        position: Point,
        dx: f64,
        dy: f64,
    },
}

#[derive(Debug, Clone)]
pub struct KeyEvent {
    pub keysym: Keysym,
    /// Text produced by the key (modifiers and compose already applied).
    pub text: Option<SharedString>,
    pub state: KeyState,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyState {
    Pressed,
    Repeated,
    Released,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MouseButton {
    Left,
    Right,
    Middle,
    Back,
    Forward,
    /// Any other evdev button code (see linux/input-event-codes.h).
    Other(u32),
}
