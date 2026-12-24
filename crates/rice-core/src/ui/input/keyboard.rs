//! Keyboard handling & focused element

use taffy::NodeId;

use super::KeyEvent;
use crate::ui::tree::Tree;

/// Keyboard handler. Holds the focused element to relay key events.
#[derive(Default)]
pub struct Keyboard {
    /// Focused element for this surface
    focus: Option<NodeId>,
}

impl Keyboard {
    /// Focus the first focusable element in the tree upon keyboard focus entering the surface.
    /// Keeps the previous focus if set.
    pub fn entered(&mut self, tree: &Tree, root: NodeId) {
        if self.focus.is_none() {
            self.set_focus(tree, first_focusable(tree, root));
        }
    }

    /// Focus the topmost focusable element after a click.
    /// `hit_path` contains the nodes under the pointer from the bottom to the top,
    /// excluding elements overlapped by a sibling at the click position.
    pub fn pointer_pressed(&mut self, tree: &Tree, hit_path: &[NodeId]) {
        let mut hits = hit_path.iter().rev();
        if let Some(&id) = hits.find(|&&id| tree.element(id).accepts_focus()) {
            self.set_focus(tree, Some(id));
        }
    }

    /// Send a key event to the focused element, then to its parents until one handles it.
    pub fn key(&self, tree: &Tree, key: &KeyEvent) {
        if let Some(focus) = self.focus {
            tree.ancestors(focus)
                .find(|&id| tree.element(id).key_event(key));
        }
    }

    /// `node` is about to be removed: if it contains the focus, move it to the closest parent
    /// that accepts it.
    pub fn forget(&mut self, tree: &Tree, node: NodeId) {
        if (self.focus).is_some_and(|focus| tree.ancestors(focus).any(|id| id == node)) {
            let mut parents = tree.ancestors(node).skip(1);
            let focus = parents.find(|&id| tree.element(id).accepts_focus());
            self.set_focus(tree, focus);
        }
    }

    /// Set the focused element and handle focus change events on the old and new ones.
    fn set_focus(&mut self, tree: &Tree, focus: Option<NodeId>) {
        if self.focus == focus {
            return;
        }
        if let Some(old) = self.focus {
            tree.element(old).focus_changed(false);
        }
        if let Some(new) = focus {
            tree.element(new).focus_changed(true);
        }
        self.focus = focus;
    }
}

/// First focusable node in tree order.
fn first_focusable(tree: &Tree, id: NodeId) -> Option<NodeId> {
    if tree.element(id).accepts_focus() {
        return Some(id);
    }
    tree.children(id)
        .find_map(|child| first_focusable(tree, child))
}
