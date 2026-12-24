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

/// State shared by all Wayland handlers. Public only to name the type of the loop's handle.
pub struct AppState {
    pub(crate) registry: RegistryState,
    pub(crate) seats: SeatState,
    pub(crate) outputs: OutputState,
    pub(crate) compositor: CompositorState,
    pub(crate) layer_shell: LayerShell,
    pub(crate) shm: Shm,
    pub(crate) qh: QueueHandle<AppState>,
    /// Used by keyboard repeat timers.
    pub(crate) loop_handle: LoopHandle<'static, AppState>,

    pub(crate) ui: Ui,
    /// The Wayland surfaces of the UI's visible layers.
    pub(crate) surfaces: Vec<Surface>,

    pub(crate) keyboard: Option<WlKeyboard>,
    /// Surface that has keyboard focus.
    pub(crate) keyboard_focus: Option<WlSurface>,
    pub(crate) pointer: Option<WlPointer>,
}

impl AppState {
    /// Finds the surface that a Wayland event is about.
    pub(crate) fn surface_mut(&mut self, wl_surface: &WlSurface) -> Option<&mut Surface> {
        let mut surfaces = self.surfaces.iter_mut();
        surfaces.find(|s| s.wl_surface() == wl_surface)
    }

    /// Sends an input event to the UI.
    pub(crate) fn send_event(&mut self, wl_surface: &WlSurface, event: Event) {
        if let Some(id) = self.surface_mut(wl_surface).map(|surface| surface.id) {
            self.ui.handle_event(id, event);
        }
    }

    /// The compositor closed a surface: tell its layer.
    pub(crate) fn surface_closed(&mut self, wl_surface: &WlSurface) {
        if let Some(id) = self.surface_mut(wl_surface).map(|surface| surface.id) {
            self.remove_surface(id);
            self.ui.layer(id).closed.call(());
        }
    }

    /// Brings the Wayland surfaces in line with the UI: creates, updates or destroys layers,
    /// then draws the ones that changed. Runs after each event loop iteration:
    /// the Wayland handlers only record what happened.
    pub(crate) fn sync(&mut self) {
        while let Some((id, config)) = self.ui.next_dirty_layer() {
            let surface = self.surfaces.iter().find(|s| s.id == id);
            match (config.visible, surface) {
                (true, Some(surface)) => surface.apply(&config),
                (true, None) => {
                    if let Err(err) = self.create_surface(id, &config) {
                        eprintln!("rice-wayland: failed to create a layer surface: {err}");
                    }
                }
                (false, _) => self.remove_surface(id),
            }
        }
        // Only once every layer is up to date, as hiding one can change the content of others.
        for surface in &mut self.surfaces {
            surface.draw_if_needed(&self.qh, &mut self.ui);
        }
    }

    fn remove_surface(&mut self, id: SurfaceId) {
        self.surfaces.retain(|s| s.id != id);
        // The compositor won't tell it, as the surface doesn't exist anymore.
        self.ui.handle_event(id, Event::PointerLeft);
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
