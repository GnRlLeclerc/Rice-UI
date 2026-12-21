use smithay_client_toolkit::reexports::client::protocol::{
    wl_keyboard::WlKeyboard, wl_surface::WlSurface,
};
use smithay_client_toolkit::reexports::client::{Connection, QueueHandle};
use smithay_client_toolkit::seat::keyboard::{
    KeyEvent, KeyboardHandler, Keysym, Modifiers, RawModifiers,
};

use crate::event::{Event, Key};
use crate::state::AppState;

/// Sends a key event to the surface that has keyboard focus.
fn send_key(state: &mut AppState, event: KeyEvent, to_event: impl FnOnce(Key) -> Event) {
    let Some(focus) = state.keyboard_focus.clone() else {
        return;
    };
    let key = Key {
        keysym: event.keysym,
        text: event.utf8.filter(|s| !s.is_empty()),
    };
    state.send_event(&focus, to_event(key));
}

/// Key repeat callback, registered when the keyboard is created.
pub(super) fn on_repeat(state: &mut AppState, _: &WlKeyboard, event: KeyEvent) {
    send_key(state, event, Event::KeyRepeated);
}

impl KeyboardHandler for AppState {
    fn enter(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        _: &WlKeyboard,
        surface: &WlSurface,
        _: u32,
        _: &[u32],
        _: &[Keysym],
    ) {
        self.keyboard_focus = Some(surface.clone());
        self.send_event(surface, Event::KeyboardEntered);
    }

    fn leave(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        _: &WlKeyboard,
        surface: &WlSurface,
        _: u32,
    ) {
        self.keyboard_focus = None;
        self.send_event(surface, Event::KeyboardLeft);
    }

    fn press_key(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        _: &WlKeyboard,
        _: u32,
        event: KeyEvent,
    ) {
        send_key(self, event, Event::KeyPressed);
    }

    fn repeat_key(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        keyboard: &WlKeyboard,
        _: u32,
        event: KeyEvent,
    ) {
        // Compositor-driven repeat (wl_keyboard v10).
        on_repeat(self, keyboard, event);
    }

    fn release_key(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        _: &WlKeyboard,
        _: u32,
        event: KeyEvent,
    ) {
        send_key(self, event, Event::KeyReleased);
    }

    fn update_modifiers(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        _: &WlKeyboard,
        _: u32,
        _: Modifiers,
        _: RawModifiers,
        _: u32,
    ) {
    }
}
