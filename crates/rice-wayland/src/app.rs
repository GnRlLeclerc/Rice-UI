use calloop::{EventLoop, LoopHandle};
use calloop_wayland_source::WaylandSource;
use rice_core::Ui;
use smithay_client_toolkit::compositor::CompositorState;
use smithay_client_toolkit::output::OutputState;
use smithay_client_toolkit::reexports::client::Connection;
use smithay_client_toolkit::reexports::client::globals::registry_queue_init;
use smithay_client_toolkit::registry::RegistryState;
use smithay_client_toolkit::seat::SeatState;
use smithay_client_toolkit::shell::wlr_layer::LayerShell;
use smithay_client_toolkit::shm::Shm;

use crate::error::{Error, Result};
use crate::state::AppState;

/// Runs a [`Ui`] on Wayland: one event loop, and a Wayland surface per visible layer.
pub struct App {
    event_loop: EventLoop<'static, AppState>,
}

impl App {
    pub fn new() -> Result<Self> {
        Ok(Self {
            event_loop: EventLoop::try_new()?,
        })
    }

    /// Get a handle to the event loop to add services, timers and channels.
    pub fn loop_handle(&self) -> LoopHandle<'static, AppState> {
        self.event_loop.handle()
    }

    /// Runs the app until all surfaces are closed.
    /// Connection to the compositor is established now.
    pub fn run(mut self, ui: Ui) -> Result<()> {
        let connection = Connection::connect_to_env()?;
        let (globals, mut event_queue) = registry_queue_init::<AppState>(&connection)?;
        let qh = event_queue.handle();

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
            loop_handle: self.loop_handle(),
            ui,
            surfaces: Vec::new(),
            keyboard: None,
            keyboard_focus: None,
            pointer: None,
        };

        // Receive the initial global state (shm formats, outputs, seats).
        event_queue.roundtrip(&mut state)?;

        WaylandSource::new(connection, event_queue)
            .insert(self.loop_handle())
            .map_err(|e| e.error)?;

        state.sync();
        while !state.surfaces.is_empty() {
            self.event_loop.dispatch(None, &mut state)?;
            state.sync();
        }
        Ok(())
    }
}
