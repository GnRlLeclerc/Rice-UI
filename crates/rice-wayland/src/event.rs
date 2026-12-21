use rice_render::kurbo::Point;
use smithay_client_toolkit::seat::keyboard::Keysym;

/// Input event delivered to a surface.
/// Positions are in logical pixels and relative to the surface's top-left corner.
#[derive(Debug, Clone)]
pub enum Event {
    PointerEntered(Point),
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
    KeyPressed(Key),
    KeyRepeated(Key),
    KeyReleased(Key),
}

#[derive(Debug, Clone)]
pub struct Key {
    pub keysym: Keysym,
    /// Text produced by the key, if any (already takes modifiers and compose into account).
    pub text: Option<String>,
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

impl MouseButton {
    pub(crate) fn from_evdev(code: u32) -> Self {
        match code {
            0x110 => Self::Left,
            0x111 => Self::Right,
            0x112 => Self::Middle,
            0x113 => Self::Back,
            0x114 => Self::Forward,
            code => Self::Other(code),
        }
    }
}
