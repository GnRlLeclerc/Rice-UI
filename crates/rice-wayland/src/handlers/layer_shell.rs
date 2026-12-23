use dpi::LogicalSize;
use smithay_client_toolkit::reexports::client::{Connection, QueueHandle};
use smithay_client_toolkit::shell::WaylandSurface;
use smithay_client_toolkit::shell::wlr_layer::{
    LayerShellHandler, LayerSurface, LayerSurfaceConfigure,
};

use crate::state::{AppState, find_surface};

/// Size used when the compositor lets us pick one but we didn't ask for any.
const FALLBACK_SIZE: LogicalSize<u32> = LogicalSize::new(256, 256);

impl LayerShellHandler for AppState {
    fn closed(&mut self, _: &Connection, _: &QueueHandle<Self>, layer: &LayerSurface) {
        self.surface_closed(layer.wl_surface());
    }

    fn configure(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        layer: &LayerSurface,
        configure: LayerSurfaceConfigure,
        _: u32,
    ) {
        let Some(surface) = find_surface(&mut self.surfaces, layer.wl_surface()) else {
            return;
        };
        // A 0 dimension means "pick your own size".
        let (w, h) = configure.new_size;
        let size = LogicalSize::new(
            if w > 0 { w } else { FALLBACK_SIZE.width },
            if h > 0 { h } else { FALLBACK_SIZE.height },
        );
        surface.configure(size);
        surface.request_redraw(&self.qh, &mut self.ui);
    }
}
