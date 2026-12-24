use dpi::{LogicalSize, PhysicalSize};
use rice_core::{Anchor, LayerConfig, SurfaceId, Ui};
use rice_render::kurbo::Affine;
use rice_render::{CpuRenderer, ImageRenderer};
use smithay_client_toolkit::compositor::FrameCallbackData;
use smithay_client_toolkit::reexports::client::QueueHandle;
use smithay_client_toolkit::reexports::client::protocol::{wl_shm, wl_surface::WlSurface};
use smithay_client_toolkit::shell::WaylandSurface;
use smithay_client_toolkit::shell::wlr_layer::LayerSurface;
use smithay_client_toolkit::shm::slot::{Buffer, SlotPool};

use crate::convert::{requested_size, rgba_to_bgra, sctk_anchor, sctk_keyboard, sctk_level};
use crate::state::AppState;

/// The Wayland surface of a UI layer, and its buffers.
pub(crate) struct Surface {
    pub id: SurfaceId,
    layer: LayerSurface,
    renderer: CpuRenderer,
    pool: SlotPool,
    buffer: Option<Buffer>,
    format: wl_shm::Format,
    /// As configured by the compositor.
    size: LogicalSize<u32>,
    /// Integer buffer scale (TODO: fractional scaling).
    scale: i32,
    configured: bool,
    /// The size or scale changed since the last frame (the UI tracks its own changes).
    dirty: bool,
    /// A frame was committed and the compositor hasn't asked for the next one yet.
    frame_pending: bool,
}

impl Surface {
    pub fn new(id: SurfaceId, layer: LayerSurface, pool: SlotPool, format: wl_shm::Format) -> Self {
        Self {
            id,
            layer,
            renderer: CpuRenderer::new(1, 1),
            pool,
            buffer: None,
            format,
            size: LogicalSize::new(0, 0),
            scale: 1,
            configured: false,
            dirty: true,
            frame_pending: false,
        }
    }

    pub fn wl_surface(&self) -> &WlSurface {
        self.layer.wl_surface()
    }

    /// Sends the layer properties to the compositor.
    pub fn apply(&self, config: &LayerConfig) {
        let layer = &self.layer;
        layer.set_layer(sctk_level(config.level));
        layer.set_anchor(sctk_anchor(config.anchor));
        layer.set_size(
            requested_size(config.width, config.anchor, Anchor::LEFT | Anchor::RIGHT),
            requested_size(config.height, config.anchor, Anchor::TOP | Anchor::BOTTOM),
        );
        let m = config.margins;
        layer.set_margin(m.top, m.right, m.bottom, m.left);
        layer.set_exclusive_zone(config.exclusive_zone);
        layer.set_keyboard_interactivity(sctk_keyboard(config.keyboard));
        layer.commit();
    }

    /// Applies a new size from the compositor.
    pub fn configure(&mut self, size: LogicalSize<u32>) {
        if size != self.size {
            self.size = size;
            self.buffer = None;
        }
        self.configured = true;
        self.dirty = true;
    }

    pub fn set_scale(&mut self, scale: i32) {
        if scale != self.scale {
            self.scale = scale;
            self.buffer = None;
            self.dirty = true;
        }
    }

    /// The compositor is ready for a new frame.
    pub fn frame_done(&mut self) {
        self.frame_pending = false;
    }

    /// Draws the surface if it changed and the compositor is ready for a frame.
    pub fn draw_if_needed(&mut self, qh: &QueueHandle<AppState>, ui: &mut Ui) {
        let dirty = self.dirty || ui.needs_redraw(self.id);
        if dirty && self.configured && !self.frame_pending {
            self.draw(qh, ui);
        }
    }

    fn draw(&mut self, qh: &QueueHandle<AppState>, ui: &mut Ui) {
        let scale = self.scale as f64;
        let size: PhysicalSize<u32> = self.size.to_physical(scale);
        if size.width == 0 || size.height == 0 {
            return;
        }
        let (width, height) = (size.width as i32, size.height as i32);
        let stride = width * 4;

        // Reuse the last buffer if the compositor released it, else take a new one from the pool.
        let buffer = match self.buffer.take() {
            Some(buffer) if self.pool.canvas(&buffer).is_some() => buffer,
            _ => match self.pool.create_buffer(width, height, stride, self.format) {
                Ok((buffer, _)) => buffer,
                Err(err) => {
                    eprintln!("rice-wayland: failed to create a buffer: {err}");
                    return;
                }
            },
        };
        let canvas = self.pool.canvas(&buffer).expect("buffer was just checked");

        let scene = ui.render(self.id, self.size.cast(), scale);
        // Also clears the previous frame.
        self.renderer.resize(size.width, size.height);
        self.renderer
            .render(|painter| scene.replay(painter, Affine::IDENTITY), canvas);
        if self.format == wl_shm::Format::Argb8888 {
            rgba_to_bgra(canvas);
        }

        let surface = self.layer.wl_surface();
        surface.set_buffer_scale(self.scale);
        surface.damage_buffer(0, 0, width, height);
        surface.frame(qh, FrameCallbackData(surface.clone()));
        (buffer.attach_to(surface)).expect("the compositor doesn't use this buffer");
        self.layer.commit();
        self.buffer = Some(buffer);
        self.dirty = false;
        self.frame_pending = true;
    }
}
