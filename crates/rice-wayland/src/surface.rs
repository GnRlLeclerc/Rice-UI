use dpi::{LogicalSize, PhysicalSize};
use rice_render::cpu::{CpuPainter, CpuRenderer};
use rice_render::text::TextContext;
use smithay_client_toolkit::compositor::FrameCallbackData;
use smithay_client_toolkit::reexports::client::QueueHandle;
use smithay_client_toolkit::reexports::client::protocol::{wl_shm, wl_surface::WlSurface};
use smithay_client_toolkit::shell::WaylandSurface;
use smithay_client_toolkit::shell::wlr_layer::{
    Anchor, KeyboardInteractivity, Layer, LayerSurface,
};
use smithay_client_toolkit::shm::slot::{Buffer, SlotPool};

use crate::event::Event;
use crate::state::AppState;

/// Content displayed by a surface
pub trait SurfaceContent {
    /// Draws the content. Works with physical pixels.
    fn paint(&mut self, frame: &mut Frame<'_>);

    /// Handles an input event. Returns `true` if the surface must be redrawn.
    fn event(&mut self, event: &Event) -> bool {
        let _ = event;
        false
    }
}

/// Everything needed to draw one frame.
pub struct Frame<'a> {
    pub painter: &'a mut CpuPainter,
    pub text: &'a mut TextContext,
    pub size: LogicalSize<f64>,
    /// Logical → physical pixel ratio.
    pub scale: f64,
}

/// Layer shell surface configuration.
pub struct LayerSurfaceOptions {
    pub namespace: String,
    pub layer: Layer,
    pub anchor: Anchor,
    /// (top, right, bottom, left), in logical pixels.
    pub margin: (i32, i32, i32, i32),
    pub exclusive_zone: Option<i32>,
    pub keyboard_interactivity: KeyboardInteractivity,
    /// Desired logical size.
    /// `None` lets the compositor decide based on anchoring both opposite edges.
    pub size: (Option<u32>, Option<u32>),
}

impl Default for LayerSurfaceOptions {
    fn default() -> Self {
        Self {
            namespace: "rice-ui".into(),
            layer: Layer::Top,
            anchor: Anchor::empty(),
            margin: (0, 0, 0, 0),
            exclusive_zone: None,
            keyboard_interactivity: KeyboardInteractivity::None,
            size: (Some(256), Some(256)),
        }
    }
}

/// Layer surface, buffers and content.
pub(crate) struct Surface {
    pub layer: LayerSurface,
    pub content: Box<dyn SurfaceContent>,
    renderer: CpuRenderer,
    pool: SlotPool,
    buffer: Option<Buffer>,
    format: wl_shm::Format,
    /// As configured by the compositor.
    size: LogicalSize<u32>,
    /// Integer buffer scale (TODO: fractional scaling).
    scale: i32,
    configured: bool,
    /// The content changed since the last presented frame.
    dirty: bool,
    /// A frame was committed and the compositor hasn't asked for the next one yet.
    frame_pending: bool,
}

impl Surface {
    pub fn new(
        layer: LayerSurface,
        content: Box<dyn SurfaceContent>,
        pool: SlotPool,
        format: wl_shm::Format,
    ) -> Self {
        Self {
            layer,
            content,
            renderer: CpuRenderer::new(PhysicalSize::new(1, 1)),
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
            self.layer.wl_surface().set_buffer_scale(scale);
            self.buffer = None;
            self.dirty = true;
        }
    }

    /// Marks the surface dirty, and draws right away if the compositor is ready for a frame.
    pub fn request_redraw(&mut self, qh: &QueueHandle<AppState>, text: &mut TextContext) {
        self.dirty = true;
        if self.configured && !self.frame_pending {
            self.draw(qh, text);
        }
    }

    /// The compositor is ready for a new frame.
    pub fn frame_done(&mut self, qh: &QueueHandle<AppState>, text: &mut TextContext) {
        self.frame_pending = false;
        if self.dirty {
            self.draw(qh, text);
        }
    }

    fn draw(&mut self, qh: &QueueHandle<AppState>, text: &mut TextContext) {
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

        self.renderer.resize(size);
        let content = &mut self.content;
        let logical_size = self.size.cast();
        self.renderer.render(canvas, |painter| {
            content.paint(&mut Frame {
                painter,
                text,
                size: logical_size,
                scale,
            });
        });
        if self.format == wl_shm::Format::Argb8888 {
            rgba_to_bgra(canvas);
        }

        let surface = self.layer.wl_surface();
        surface.damage_buffer(0, 0, width, height);
        surface.frame(qh, FrameCallbackData(surface.clone()));
        if let Err(err) = buffer.attach_to(surface) {
            eprintln!("rice-wayland: failed to attach a buffer: {err}");
            return;
        }
        self.layer.commit();
        self.buffer = Some(buffer);
        self.dirty = false;
        self.frame_pending = true;
    }
}

/// Picks the shm format matching the renderer's RGBA byte order
pub(crate) fn pick_format(available: &[wl_shm::Format]) -> wl_shm::Format {
    match available.contains(&wl_shm::Format::Abgr8888) {
        true => wl_shm::Format::Abgr8888,
        false => wl_shm::Format::Argb8888,
    }
}

fn rgba_to_bgra(pixels: &mut [u8]) {
    for pixel in pixels.as_chunks_mut::<4>().0 {
        pixel.swap(0, 2);
    }
}
