//! Pointer handling: hover, press and release, scroll.

use rice_render::kurbo::{Point, Rect};
use taffy::NodeId;

use super::{MouseButton, PointerEvent};
use crate::ui::tree::{Hit, Tree};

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
    pub fn moved(&mut self, tree: &Tree, hit_path: &[Hit], position: Point) {
        self.set_hovered(tree, hit_path);
        let event = |rect| PointerEvent::Moved(local(position, rect));
        match self.grab {
            Some((grab, _)) => {
                let rect = tree.absolute_rect(grab);
                tree.element(grab).pointer_event(&event(rect));
            }
            None => {
                send(tree, hit_path, event);
            }
        }
    }

    /// Pointer left the surface: clear the hovered elements and cancel the grab.
    /// While a button is held, compositors keep sending moves even outside of the surface,
    /// so leaving means that the release will not come (e.g. the surface was hidden).
    pub fn left(&mut self, tree: &Tree) {
        self.cancel_grab(tree);
        self.set_hovered(tree, &[]);
    }

    /// Pointer pressed: send the event to the topmost element that handles it.
    /// It becomes grabbed. Other buttons are ignored until the release.
    pub fn pressed(&mut self, tree: &Tree, hit_path: &[Hit], position: Point, button: MouseButton) {
        if self.grab.is_some_and(|(_, held)| held != button) {
            return;
        }
        // The same button can't be pressed twice: its release was missed.
        self.cancel_grab(tree);
        let grab = send(tree, hit_path, |rect| PointerEvent::Pressed {
            position: local(position, rect),
            button,
        });
        self.grab = grab.map(|id| (id, button));
    }

    /// Pointer released: clear the grab and send the release event to the previously grabbed
    /// element.
    pub fn released(&mut self, tree: &Tree, position: Point, button: MouseButton) {
        if let Some((grab, _)) = self.grab.take_if(|(_, held)| *held == button) {
            let rect = tree.absolute_rect(grab);
            tree.element(grab).pointer_event(&PointerEvent::Released {
                position: local(position, rect),
                button,
                inside: rect.contains(position),
            });
        }
    }

    /// Pointer scrolled: send the event to the topmost element that handles it.
    pub fn scrolled(&self, tree: &Tree, hit_path: &[Hit], position: Point, dx: f64, dy: f64) {
        send(tree, hit_path, |rect| PointerEvent::Scrolled {
            position: local(position, rect),
            dx,
            dy,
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
    fn set_hovered(&mut self, tree: &Tree, hit_path: &[Hit]) {
        let hovered: Vec<NodeId> = hit_path.iter().map(|hit| hit.id).collect();
        for &id in &self.hovered {
            if !hovered.contains(&id) {
                tree.element(id).pointer_event(&PointerEvent::Left);
            }
        }
        for &id in &hovered {
            if !self.hovered.contains(&id) {
                tree.element(id).pointer_event(&PointerEvent::Entered);
            }
        }
        self.hovered = hovered;
    }
}

/// Send an event to the elements of `hit_path` from the top to the bottom, until one handles it
/// and returns the one that did.
/// `event` builds the event from the rect of each element because positions are relative to it.
fn send(tree: &Tree, hit_path: &[Hit], event: impl Fn(Rect) -> PointerEvent) -> Option<NodeId> {
    hit_path
        .iter()
        .rev()
        .find(|hit| tree.element(hit.id).pointer_event(&event(hit.rect)))
        .map(|hit| hit.id)
}

/// Convert a position from surface coordinates to coordinates relative to `rect`.
fn local(position: Point, rect: Rect) -> Point {
    position - rect.origin().to_vec2()
}
