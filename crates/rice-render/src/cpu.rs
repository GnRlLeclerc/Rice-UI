//! CPU rendering with vello_cpu

use anyrender::ImageRenderer;
use anyrender_vello_cpu::VelloCpuImageRenderer;
use dpi::PhysicalSize;

pub use anyrender_vello_cpu::VelloCpuScenePainter as CpuPainter;

pub struct CpuRenderer {
    inner: VelloCpuImageRenderer,
    size: PhysicalSize<u32>,
}

impl CpuRenderer {
    pub fn new(size: PhysicalSize<u32>) -> Self {
        Self {
            inner: VelloCpuImageRenderer::new(size.width, size.height),
            size,
        }
    }

    pub fn size(&self) -> PhysicalSize<u32> {
        self.size
    }

    pub fn resize(&mut self, size: PhysicalSize<u32>) {
        if self.size != size {
            self.inner.resize(size.width, size.height);
            self.size = size;
        }
    }

    /// Clear the buffer and redraw the scene into it.
    pub fn render(&mut self, buffer: &mut [u8], draw: impl FnOnce(&mut CpuPainter)) {
        self.inner.reset();
        self.inner.render(draw, buffer);
    }
}
