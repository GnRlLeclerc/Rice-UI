use calloop::EventLoop;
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
    state: AppState,
}

impl App {
    pub fn new(ui: Ui) -> Result<Self> {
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
            ui,
            surfaces: Vec::new(),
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

    /// Runs the event loop until no surface is left.
    pub fn run(mut self) -> Result<()> {
        self.state.sync();
        while !self.state.exit {
            self.event_loop.dispatch(None, &mut self.state)?;
            self.state.sync();
        }
        Ok(())
    }
}
