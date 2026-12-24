//! Pointer handling: hover, press and release, scroll.

use rice_render::kurbo::Point;
use taffy::NodeId;

use super::{MouseButton, PointerEvent};
use crate::ui::tree::Tree;

/// Elements of a surface the pointer is interacting with.
#[derive(Default)]
pub struct Pointer {
    /// Nodes under the pointer from the root down (bottom layer to up).
    hovered: Vec<NodeId>,
    /// Node that handled the last press and the button that was pressed.
    /// It is sent every move event until this button is released.
    grab: Option<(NodeId, MouseButton)>,
}

impl Pointer {
    /// Pointer moved: update the hovered element and send a move event to the grabbed one
    /// or topmost one that can handle it.
    pub fn moved(&mut self, tree: &Tree, hit_path: &[NodeId], position: Point) {
        self.set_hovered(tree, hit_path);
        let targets = match &self.grab {
            Some((grab, _)) => std::slice::from_ref(grab),
            None => hit_path,
        };
        send(tree, targets, position, PointerEvent::Moved);
    }

    /// Pointer left the surface: clear the hovered elements and cancel the grab.
    /// While a button is held, compositors keep sending moves even outside of the surface,
    /// so leaving means that the release will not come (e.g. the surface was hidden).
    pub fn left(&mut self, tree: &Tree) {
        self.cancel_grab(tree);
        self.set_hovered(tree, &[]);
    }

    /// `node` is about to be removed: end the hover and grab of the elements inside it.
    pub fn forget(&mut self, tree: &Tree, node: NodeId) {
        if (self.grab).is_some_and(|(grab, _)| tree.ancestors(grab).any(|id| id == node)) {
            self.cancel_grab(tree);
        }
        // The hovered elements after `node` are inside it.
        if let Some(index) = self.hovered.iter().position(|&id| id == node) {
            for id in self.hovered.drain(index..) {
                tree.element(id).pointer_event(&PointerEvent::Left);
            }
        }
    }

    /// Pointer pressed: send the event to the topmost element that handles it.
    /// It becomes grabbed. Other buttons are ignored until the release.
    pub fn pressed(
        &mut self,
        tree: &Tree,
        hit_path: &[NodeId],
        position: Point,
        button: MouseButton,
    ) {
        if self.grab.is_some_and(|(_, held)| held != button) {
            return;
        }
        // The same button can't be pressed twice: its release was missed.
        self.cancel_grab(tree);
        let grab = send(tree, hit_path, position, |position| PointerEvent::Pressed {
            position,
            button,
        });
        self.grab = grab.map(|id| (id, button));
    }

    /// Pointer released: clear the grab and send the release event to the previously grabbed
    /// element.
    pub fn released(&mut self, tree: &Tree, position: Point, button: MouseButton) {
        if let Some((grab, _)) = self.grab.take_if(|(_, held)| *held == button) {
            let inside = tree.absolute_rect(grab).contains(position);
            send(tree, &[grab], position, |position| PointerEvent::Released {
                position,
                button,
                inside,
            });
        }
    }

    /// Pointer scrolled: send the event to the topmost element that handles it.
    pub fn scrolled(&self, tree: &Tree, hit_path: &[NodeId], position: Point, dx: f64, dy: f64) {
        send(tree, hit_path, position, |position| {
            PointerEvent::Scrolled { position, dx, dy }
        });
    }

    /// End the grab without a release.
    fn cancel_grab(&mut self, tree: &Tree) {
        if let Some((grab, _)) = self.grab.take() {
            tree.element(grab).pointer_event(&PointerEvent::Canceled);
        }
    }

    /// Set the hovered elements (topmost of the hit path that handle it),
    /// and send `Left` and `Entered` events to the ones that changed.
    fn set_hovered(&mut self, tree: &Tree, hit_path: &[NodeId]) {
        for &id in &self.hovered {
            if !hit_path.contains(&id) {
                tree.element(id).pointer_event(&PointerEvent::Left);
            }
        }
        for &id in hit_path {
            if !self.hovered.contains(&id) {
                tree.element(id).pointer_event(&PointerEvent::Entered);
            }
        }
        self.hovered = hit_path.to_vec();
    }
}

/// Send an event to the elements of `path` from the top to the bottom, until one handles it
/// and returns the one that did.
/// `event` builds the event from the position relative to each element.
fn send(
    tree: &Tree,
    path: &[NodeId],
    position: Point,
    event: impl Fn(Point) -> PointerEvent,
) -> Option<NodeId> {
    path.iter().rev().copied().find(|&id| {
        let origin = tree.absolute_rect(id).origin();
        let event = event(position - origin.to_vec2());
        tree.element(id).pointer_event(&event)
    })
}
