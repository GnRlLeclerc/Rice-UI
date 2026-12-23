use calloop::LoopHandle;
use rice_core::input::Event;
use rice_core::{LayerConfig, SurfaceId, Ui};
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
use smithay_client_toolkit::shm::slot::SlotPool;

use crate::convert::{pick_format, sctk_level};
use crate::error::Result;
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

    pub ui: Ui,
    /// The Wayland surfaces of the UI's visible layers.
    pub surfaces: Vec<Surface>,

    pub keyboard: Option<WlKeyboard>,
    /// Surface that has keyboard focus.
    pub keyboard_focus: Option<WlSurface>,
    pub pointer: Option<WlPointer>,
    pub exit: bool,
}

impl AppState {
    /// Sends an input event to the UI. Redraws happen in [`AppState::sync`].
    pub fn send_event(&mut self, wl_surface: &WlSurface, event: Event) {
        if let Some(surface) = find_surface(&mut self.surfaces, wl_surface) {
            self.ui.handle_event(surface.id, event);
        }
    }

    /// The compositor closed a surface: hide its layer.
    pub fn surface_closed(&mut self, wl_surface: &WlSurface) {
        if let Some(surface) = find_surface(&mut self.surfaces, wl_surface) {
            self.ui.layer(surface.id).visible.set(false);
        }
        self.surfaces.retain(|s| s.wl_surface() != wl_surface);
    }

    /// Brings the Wayland surfaces in line with the UI: creates, updates or destroys layers,
    /// and redraws the ones that changed. Runs after each event loop iteration.
    pub fn sync(&mut self) {
        for id in self.ui.surfaces() {
            let index = self.surfaces.iter().position(|s| s.id == id);
            if let Some(config) = self.ui.layer_config_if_dirty(id) {
                match (config.visible, index) {
                    (true, None) => {
                        if let Err(err) = self.create_surface(id, &config) {
                            eprintln!("rice-wayland: failed to create a layer surface: {err}");
                        }
                    }
                    (true, Some(index)) => self.surfaces[index].apply(&config),
                    (false, index) => {
                        if let Some(index) = index {
                            self.surfaces.remove(index);
                        }
                        // The compositor won't tell it, as the surface doesn't exist anymore.
                        self.ui.handle_event(id, Event::PointerLeft);
                    }
                }
            }
        }
        // Only once every layer is up to date, as hiding one can change the content of others.
        for surface in &mut self.surfaces {
            if self.ui.needs_redraw(surface.id) {
                surface.request_redraw(&self.qh, &mut self.ui);
            }
        }
        self.exit = self.surfaces.is_empty();
    }

    fn create_surface(&mut self, id: SurfaceId, config: &LayerConfig) -> Result<()> {
        let wl_surface = self.compositor.create_surface(&self.qh);
        let namespace = self.ui.layer(id).namespace.clone();
        let layer = self.layer_shell.create_layer_surface(
            &self.qh,
            wl_surface,
            sctk_level(config.level),
            Some(namespace),
            None,
        );
        let pool = SlotPool::new(256 * 256 * 4, &self.shm)?;
        let surface = Surface::new(id, layer, pool, pick_format(self.shm.formats()));
        // This first commit has no buffer: the compositor answers with a configure.
        surface.apply(config);
        self.surfaces.push(surface);
        Ok(())
    }
}

/// Finds the surface that a Wayland event is about.
/// Only borrows the surfaces, as handling the event also needs the UI.
pub(crate) fn find_surface<'a>(
    surfaces: &'a mut [Surface],
    wl_surface: &WlSurface,
) -> Option<&'a mut Surface> {
    surfaces.iter_mut().find(|s| s.wl_surface() == wl_surface)
}
