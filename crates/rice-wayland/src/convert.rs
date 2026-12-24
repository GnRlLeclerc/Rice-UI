//! Conversions from our types to Wayland's.

use rice_core::input::MouseButton;
use rice_core::{Anchor, KeyboardMode, LayerLevel};
use smithay_client_toolkit::reexports::client::protocol::wl_shm;
use smithay_client_toolkit::seat::pointer::{
    BTN_BACK, BTN_EXTRA, BTN_FORWARD, BTN_LEFT, BTN_MIDDLE, BTN_RIGHT, BTN_SIDE,
};
use smithay_client_toolkit::shell::wlr_layer::{self, KeyboardInteractivity};

/// Size of a layer when neither the app nor the compositor picks one.
pub(crate) const DEFAULT_SIZE: u32 = 256;

/// Size to ask for on one axis. 0 means stretched between both `edges`:
/// compositors only accept it from layers anchored to them.
pub(crate) fn requested_size(size: Option<u32>, anchor: Anchor, edges: Anchor) -> u32 {
    let stretched = anchor.contains(edges);
    size.unwrap_or(if stretched { 0 } else { DEFAULT_SIZE })
}

/// Picks the shm format matching the renderer's RGBA byte order
pub(crate) fn pick_format(available: &[wl_shm::Format]) -> wl_shm::Format {
    match available.contains(&wl_shm::Format::Abgr8888) {
        true => wl_shm::Format::Abgr8888,
        false => wl_shm::Format::Argb8888,
    }
}

pub(crate) fn rgba_to_bgra(pixels: &mut [u8]) {
    for pixel in pixels.as_chunks_mut::<4>().0 {
        pixel.swap(0, 2);
    }
}

pub(crate) fn sctk_level(level: LayerLevel) -> wlr_layer::Layer {
    match level {
        LayerLevel::Background => wlr_layer::Layer::Background,
        LayerLevel::Bottom => wlr_layer::Layer::Bottom,
        LayerLevel::Top => wlr_layer::Layer::Top,
        LayerLevel::Overlay => wlr_layer::Layer::Overlay,
    }
}

pub(crate) fn sctk_anchor(anchor: Anchor) -> wlr_layer::Anchor {
    let mut result = wlr_layer::Anchor::empty();
    for (ours, theirs) in [
        (Anchor::TOP, wlr_layer::Anchor::TOP),
        (Anchor::BOTTOM, wlr_layer::Anchor::BOTTOM),
        (Anchor::LEFT, wlr_layer::Anchor::LEFT),
        (Anchor::RIGHT, wlr_layer::Anchor::RIGHT),
    ] {
        if anchor.contains(ours) {
            result |= theirs;
        }
    }
    result
}

pub(crate) fn sctk_keyboard(mode: KeyboardMode) -> KeyboardInteractivity {
    match mode {
        KeyboardMode::None => KeyboardInteractivity::None,
        KeyboardMode::Exclusive => KeyboardInteractivity::Exclusive,
        KeyboardMode::OnDemand => KeyboardInteractivity::OnDemand,
    }
}

/// Converts an evdev button code (see linux/input-event-codes.h).
pub(crate) fn mouse_button(code: u32) -> MouseButton {
    match code {
        BTN_LEFT => MouseButton::Left,
        BTN_RIGHT => MouseButton::Right,
        BTN_MIDDLE => MouseButton::Middle,
        // Mice use either one or the other for the same buttons.
        BTN_SIDE | BTN_BACK => MouseButton::Back,
        BTN_EXTRA | BTN_FORWARD => MouseButton::Forward,
        code => MouseButton::Other(code),
    }
}
