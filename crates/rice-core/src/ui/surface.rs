//! Wayland surface handling. Ties everything together.

use dpi::LogicalSize;
use rice_render::anyrender::Scene;
use taffy::NodeId;

use super::input::{Event, keyboard::Keyboard, pointer::Pointer};
use super::layer::Layer;
use super::tree::Tree;
use crate::Tracker;

/// Surface identifier (wraps the root node id)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SurfaceId(pub(super) NodeId);

impl SurfaceId {
    pub fn root(self) -> NodeId {
        self.0
    }
}

/// Layer shell surface handling.
pub(super) struct Surface {
    /// Root element
    pub root: NodeId,
    /// Layer configuration
    pub layer: Layer,
    /// Dirty when the layer properties changed.
    pub config: Tracker,
    /// Dirty when a style or a measured element changed.
    pub layout: Tracker,
    /// Dirty when something painted changed.
    pub paint: Tracker,
    /// Size and scale of the last layout.
    pub size: LogicalSize<f64>,
    pub scale: f64,
    pub scene: Scene,
    pub pointer: Pointer,
    pub keyboard: Keyboard,
}

impl Surface {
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
