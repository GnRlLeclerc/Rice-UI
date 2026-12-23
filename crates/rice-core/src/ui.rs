//! The UI tree of a whole app.

pub mod elements;
pub mod input;
pub mod layer;
pub mod surface;
#[cfg(test)]
mod tests;
mod tree;

use dpi::LogicalSize;
use rice_render::anyrender::Scene;
use rice_render::text::TextContext;
use taffy::{NodeId, Style};

use crate::Property;
use elements::Element;
use input::Event;
use layer::{Layer, LayerConfig};
use surface::{Surface, SurfaceId};
use tree::Tree;

/// UI tree of a whole app (may contain multiple surfaces).
pub struct Ui {
    tree: Tree,
    surfaces: Vec<Surface>,
    text: TextContext,
}

impl Default for Ui {
    fn default() -> Self {
        Self::new()
    }
}

impl Ui {
    pub fn new() -> Self {
        Self {
            tree: Tree::new(),
            surfaces: Vec::new(),
            text: TextContext::new(),
        }
    }

    /// Declares a layer surface. `root` always fills the surface: its style's size is ignored.
    pub fn add_layer(&mut self, layer: Layer, root: impl Element, style: Style) -> SurfaceId {
        let root = self.tree.add(None, root, style);
        let surface = Surface::new(root, layer);
        let id = surface.id();
        self.surfaces.push(surface);
        id
    }

    /// Adds `element` as the last child of `parent`.
    pub fn append(&mut self, parent: NodeId, element: impl Element, style: Style) -> NodeId {
        let node = self.tree.add(Some(parent), element, style);
        // Only the surface containing `parent` changed.
        let root = self.tree.root_of(parent);
        if let Some(surface) = self.surfaces.iter().find(|s| s.id().root() == root) {
            surface.mark_dirty();
        }
        node
    }

    /// The layout style of a node, e.g. to bind it to other properties.
    pub fn style(&self, node: NodeId) -> Property<Style> {
        self.tree.style(node).clone()
    }

    // --- Platform API ---

    pub fn surfaces(&self) -> Vec<SurfaceId> {
        self.surfaces.iter().map(Surface::id).collect()
    }

    pub fn layer(&self, id: SurfaceId) -> &Layer {
        &self.surface(id).layer
    }

    /// The layer configuration, if it changed since the last call.
    pub fn layer_config_if_dirty(&self, id: SurfaceId) -> Option<LayerConfig> {
        self.surface(id).config_if_dirty()
    }

    pub fn needs_redraw(&self, id: SurfaceId) -> bool {
        self.surface(id).needs_redraw()
    }

    /// Compute the layout for the given surface if needed and then paint it.
    pub fn render(&mut self, id: SurfaceId, size: LogicalSize<f64>, scale: f64) -> &Scene {
        let surface = find_surface(&mut self.surfaces, id);
        surface.render(&mut self.tree, &mut self.text, size, scale)
    }

    pub fn handle_event(&mut self, id: SurfaceId, event: Event) {
        let surface = find_surface(&mut self.surfaces, id);
        surface.handle_event(&self.tree, event);
    }

    fn surface(&self, id: SurfaceId) -> &Surface {
        self.surfaces
            .iter()
            .find(|s| s.id() == id)
            .expect("unknown surface")
    }
}

/// Get a surface by its id.
fn find_surface(surfaces: &mut [Surface], id: SurfaceId) -> &mut Surface {
    surfaces
        .iter_mut()
        .find(|s| s.id() == id)
        .expect("unknown surface")
}
