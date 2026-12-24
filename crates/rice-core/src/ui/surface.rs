//! A surface of the UI: ties its layer, layout, painting and input together.

use dpi::LogicalSize;
use rice_render::PaintScene;
use rice_render::anyrender::Scene;
use rice_render::kurbo::Point;
use rice_render::text::TextContext;
use taffy::NodeId;

use super::elements::PaintContext;
use super::input::{Event, keyboard::Keyboard, pointer::Pointer};
use super::layer::{Layer, LayerConfig};
use super::tree::Tree;
use crate::Tracker;

/// Surface identifier (wraps the root node id)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SurfaceId(NodeId);

impl SurfaceId {
    pub fn root(self) -> NodeId {
        self.0
    }
}

/// Layer shell surface handling.
pub(super) struct Surface {
    /// Root element
    root: NodeId,
    /// Layer configuration
    pub layer: Layer,
    /// Dirty when the layer properties changed.
    config: Tracker,
    /// Dirty when a style or a measured element changed.
    layout: Tracker,
    /// Dirty when something painted changed.
    paint: Tracker,
    /// Size and scale of the last layout.
    size: LogicalSize<f64>,
    scale: f64,
    scene: Scene,
    pointer: Pointer,
    keyboard: Keyboard,
}

impl Surface {
    pub fn new(root: NodeId, layer: Layer) -> Self {
        Self {
            root,
            layer,
            config: Tracker::new(),
            layout: Tracker::new(),
            paint: Tracker::new(),
            size: LogicalSize::new(0.0, 0.0),
            scale: 1.0,
            scene: Scene::new(),
            pointer: Pointer::default(),
            keyboard: Keyboard::default(),
        }
    }

    pub fn id(&self) -> SurfaceId {
        SurfaceId(self.root)
    }

    /// Get a snapshot of the layer configuration if it has changed,
    /// and update the tracker.
    pub fn config_if_dirty(&self) -> Option<LayerConfig> {
        (self.config.is_dirty()).then(|| self.config.track(|| self.layer.config()))
    }

    pub fn needs_redraw(&self) -> bool {
        self.layout.is_dirty() || self.paint.is_dirty()
    }

    /// Forces a new layout computation (always followed by a repaint).
    /// Used after a change that the trackers can't see (e.g. a new element).
    pub fn mark_dirty(&self) {
        self.layout.mark_dirty();
    }

    /// Forget everything about `node` and its children before they are removed from the tree.
    pub fn forget(&mut self, tree: &Tree, node: NodeId) {
        self.pointer.forget(tree, node);
        self.keyboard.forget(tree, node);
        self.mark_dirty();
    }

    /// Compute the surface layout if needed and then paint it.
    pub fn render(
        &mut self,
        tree: &mut Tree,
        text: &mut TextContext,
        size: LogicalSize<f64>,
        scale: f64,
    ) -> &Scene {
        if self.layout.is_dirty() || self.size != size || self.scale != scale {
            self.size = size;
            self.scale = scale;
            (self.layout).track(|| tree.compute_layout(self.root, size, scale, text));
        }

        self.scene.reset();
        let mut context = PaintContext {
            scene: &mut self.scene,
            text,
            scale,
        };
        (self.paint).track(|| tree.paint(&mut context, self.root, Point::ZERO));
        &self.scene
    }

    /// Handles an event by passing it to the proper element.
    pub fn handle_event(&mut self, tree: &Tree, event: Event) {
        let hit_path = |position| tree.hit_path(self.root, position);
        match event {
            Event::PointerMoved(position) => {
                self.pointer.moved(tree, &hit_path(position), position)
            }
            Event::PointerLeft => self.pointer.left(tree),
            Event::PointerPressed { position, button } => {
                let hit_path = hit_path(position);
                self.keyboard.pointer_pressed(tree, &hit_path);
                self.pointer.pressed(tree, &hit_path, position, button);
            }
            Event::PointerReleased { position, button } => {
                self.pointer.released(tree, position, button);
            }
            Event::Scrolled { position, dx, dy } => {
                self.pointer
                    .scrolled(tree, &hit_path(position), position, dx, dy);
            }
            Event::KeyboardEntered => self.keyboard.entered(tree, self.root),
            Event::KeyboardLeft => {}
            Event::Key(key) => self.keyboard.key(tree, &key),
        }
    }
}
