use dpi::LogicalSize;
use smithay_client_toolkit::reexports::client::{Connection, QueueHandle};
use smithay_client_toolkit::shell::WaylandSurface;
use smithay_client_toolkit::shell::wlr_layer::{
    LayerShellHandler, LayerSurface, LayerSurfaceConfigure,
};

use crate::convert::DEFAULT_SIZE;
use crate::state::AppState;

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
        let Some(surface) = self.surface_mut(layer.wl_surface()) else {
            return;
        };
        // A 0 dimension means "pick your own size".
        let (w, h) = configure.new_size;
        let size = LogicalSize::new(
            if w > 0 { w } else { DEFAULT_SIZE },
            if h > 0 { h } else { DEFAULT_SIZE },
        );
        surface.configure(size);
    }
}
