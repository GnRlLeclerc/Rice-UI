use calloop::LoopHandle;
use rice_render::text::TextContext;
use smithay_client_toolkit::compositor::CompositorState;
use smithay_client_toolkit::output::OutputState;
use smithay_client_toolkit::reexports::client::QueueHandle;
use smithay_client_toolkit::reexports::client::protocol::{
    wl_keyboard::WlKeyboard, wl_pointer::WlPointer, wl_surface::WlSurface,
};
use smithay_client_toolkit::registry::RegistryState;
use smithay_client_toolkit::seat::SeatState;
use smithay_client_toolkit::shell::wlr_layer::LayerShell;
use smithay_client_toolkit::shm::Shm;

use crate::event::Event;
use crate::surface::Surface;

/// State shared by all Wayland handlers.
pub(crate) struct AppState {
    pub registry: RegistryState,
    pub seats: SeatState,
    pub outputs: OutputState,
    pub compositor: CompositorState,
    pub layer_shell: LayerShell,
    pub shm: Shm,
    pub qh: QueueHandle<AppState>,
    /// Used by keyboard repeat timers.
    pub loop_handle: LoopHandle<'static, AppState>,

    pub surfaces: Vec<Surface>,
    pub text: TextContext,

    pub keyboard: Option<WlKeyboard>,
    /// Surface that has keyboard focus.
    pub keyboard_focus: Option<WlSurface>,
    pub pointer: Option<WlPointer>,
    pub exit: bool,
}

impl AppState {
    pub fn surface_mut(&mut self, wl_surface: &WlSurface) -> Option<&mut Surface> {
        self.surfaces
            .iter_mut()
            .find(|s| s.wl_surface() == wl_surface)
    }

    /// Requests a redraw of the given surface.
    pub fn redraw(&mut self, wl_surface: &WlSurface) {
        let Some(surface) = self
            .surfaces
            .iter_mut()
            .find(|s| s.wl_surface() == wl_surface)
        else {
            return;
        };
        surface.request_redraw(&self.qh, &mut self.text);
    }

    /// Sends an input event to a surface's content, redrawing if it asks to.
    pub fn send_event(&mut self, wl_surface: &WlSurface, event: Event) {
        let Some(surface) = self.surface_mut(wl_surface) else {
            return;
        };
        if surface.content.event(&event) {
            self.redraw(wl_surface);
        }
    }

    pub fn remove_surface(&mut self, wl_surface: &WlSurface) {
        self.surfaces.retain(|s| s.wl_surface() != wl_surface);
        if self.surfaces.is_empty() {
            self.exit = true;
        }
    }
}
