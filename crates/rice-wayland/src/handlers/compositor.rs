use smithay_client_toolkit::compositor::CompositorHandler;
use smithay_client_toolkit::reexports::client::protocol::{wl_output, wl_surface::WlSurface};
use smithay_client_toolkit::reexports::client::{Connection, QueueHandle};

use crate::state::{AppState, find_surface};

impl CompositorHandler for AppState {
    fn scale_factor_changed(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        wl_surface: &WlSurface,
        new_factor: i32,
    ) {
        if let Some(surface) = find_surface(&mut self.surfaces, wl_surface) {
            surface.set_scale(new_factor);
            surface.request_redraw(&self.qh, &mut self.ui);
        }
    }

    fn transform_changed(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        _: &WlSurface,
        _: wl_output::Transform,
    ) {
    }

    fn frame(&mut self, _: &Connection, _: &QueueHandle<Self>, wl_surface: &WlSurface, _: u32) {
        if let Some(surface) = find_surface(&mut self.surfaces, wl_surface) {
            surface.frame_done(&self.qh, &mut self.ui);
        }
    }

    fn surface_enter(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        _: &WlSurface,
        _: &wl_output::WlOutput,
    ) {
    }

    fn surface_leave(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        _: &WlSurface,
        _: &wl_output::WlOutput,
    ) {
    }
}
