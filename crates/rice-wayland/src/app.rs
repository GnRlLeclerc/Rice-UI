use calloop::EventLoop;
use calloop_wayland_source::WaylandSource;
use rice_render::text::TextContext;
use smithay_client_toolkit::compositor::CompositorState;
use smithay_client_toolkit::output::OutputState;
use smithay_client_toolkit::reexports::client::Connection;
use smithay_client_toolkit::reexports::client::globals::registry_queue_init;
use smithay_client_toolkit::registry::RegistryState;
use smithay_client_toolkit::seat::SeatState;
use smithay_client_toolkit::shell::WaylandSurface;
use smithay_client_toolkit::shell::wlr_layer::LayerShell;
use smithay_client_toolkit::shm::Shm;
use smithay_client_toolkit::shm::slot::SlotPool;

use crate::error::{Error, Result};
use crate::state::AppState;
use crate::surface::{LayerSurfaceOptions, Surface, SurfaceContent, pick_format};

/// Main app struct (manages event loop and multiple surfaces).
pub struct App {
    event_loop: EventLoop<'static, AppState>,
    state: AppState,
}

impl App {
    pub fn new() -> Result<Self> {
        let connection = Connection::connect_to_env()?;
        let (globals, mut event_queue) = registry_queue_init::<AppState>(&connection)?;
        let qh = event_queue.handle();
        let event_loop = EventLoop::<AppState>::try_new()?;

        let mut state = AppState {
            registry: RegistryState::new(&globals),
            seats: SeatState::new(&globals, &qh),
            outputs: OutputState::new(&globals, &qh),
            compositor: CompositorState::bind(&globals, &qh)
                .map_err(|e| Error::MissingGlobal("wl_compositor", e))?,
            layer_shell: LayerShell::bind(&globals, &qh)
                .map_err(|e| Error::MissingGlobal("wlr-layer-shell", e))?,
            shm: Shm::bind(&globals, &qh).map_err(|e| Error::MissingGlobal("wl_shm", e))?,
            qh,
            loop_handle: event_loop.handle(),
            surfaces: Vec::new(),
            text: TextContext::new(),
            keyboard: None,
            keyboard_focus: None,
            pointer: None,
            exit: false,
        };

        // Receive the initial global state (shm formats, outputs, seats).
        event_queue.roundtrip(&mut state)?;

        WaylandSource::new(connection, event_queue)
            .insert(event_loop.handle())
            .map_err(|e| e.error)?;

        Ok(Self { event_loop, state })
    }

    /// Creates a layer shell surface showing the given content.
    pub fn add_layer_surface(
        &mut self,
        options: LayerSurfaceOptions,
        content: impl SurfaceContent + 'static,
    ) -> Result<()> {
        let state = &mut self.state;
        let wl_surface = state.compositor.create_surface(&state.qh);
        let layer = state.layer_shell.create_layer_surface(
            &state.qh,
            wl_surface,
            options.layer,
            Some(options.namespace),
            None,
        );
        layer.set_anchor(options.anchor);
        layer.set_keyboard_interactivity(options.keyboard_interactivity);
        let (top, right, bottom, left) = options.margin;
        layer.set_margin(top, right, bottom, left);
        if let Some(zone) = options.exclusive_zone {
            layer.set_exclusive_zone(zone);
        }
        layer.set_size(options.size.0.unwrap_or(0), options.size.1.unwrap_or(0));
        // Initial commit without a buffer to make the compositor answer with a configure.
        layer.commit();

        let pool = SlotPool::new(256 * 256 * 4, &state.shm)?;
        let format = pick_format(state.shm.formats());
        state
            .surfaces
            .push(Surface::new(layer, Box::new(content), pool, format));
        Ok(())
    }

    /// Run the event loop until all surfaces are closed.
    pub fn run(mut self) -> Result<()> {
        while !self.state.exit {
            self.event_loop.dispatch(None, &mut self.state)?;
        }
        Ok(())
    }
}
