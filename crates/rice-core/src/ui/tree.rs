//! Tree of elements (handled by taffy).

use dpi::LogicalSize;
use rice_render::kurbo::{Point, Rect, Vec2};
use rice_render::text::TextContext;
use taffy::prelude::length;
use taffy::{AvailableSpace, Dimension, Display, NodeId, Style, TaffyTree, TraversePartialTree};

use super::elements::{Element, MeasureContext, PaintContext};
use crate::Property;

/// Layout tree of elements.
pub(super) struct Tree(TaffyTree<ElementNode>);

/// Element in the Taffy tree (dependency graph node + taffy style).
struct ElementNode {
    /// The actual element with its properties
    element: Box<dyn Element>,
    /// Taffy-side layout style, which is copied into taffy before each layout computation.
    style: Property<Style>,
}

impl Default for Tree {
    fn default() -> Self {
        Self(TaffyTree::new())
    }
}

impl Tree {
    /// Adds `element` as the last child of `parent`, or as a new root.
    pub fn add(&mut self, parent: Option<NodeId>, element: impl Element, style: Style) -> NodeId {
        let node = ElementNode {
            element: Box::new(element),
            style: Property::new(style.clone()),
        };
        let id = (self.0.new_leaf_with_context(style, node)).expect("adding a node can't fail");
        if let Some(parent) = parent {
            self.0.add_child(parent, id).expect("parent exists");
        }
        id
    }

    /// Removes a node and all the ones under it recursively.
    pub fn remove(&mut self, id: NodeId) {
        let children = self.0.children(id).expect("node exists");
        self.0.remove(id).expect("node exists");
        for child in children {
            self.remove(child);
        }
    }

    fn node(&self, id: NodeId) -> &ElementNode {
        (self.0.get_node_context(id)).expect("every node has a context")
    }

    pub fn element(&self, id: NodeId) -> &dyn Element {
        self.node(id).element.as_ref()
    }

    pub fn style(&self, id: NodeId) -> &Property<Style> {
        &self.node(id).style
    }

    pub fn parent(&self, id: NodeId) -> Option<NodeId> {
        self.0.parent(id)
    }

    /// The children of a node, without the ones that are not displayed.
    pub fn children(&self, id: NodeId) -> impl DoubleEndedIterator<Item = NodeId> {
        let count = TraversePartialTree::child_count(&self.0, id);
        let children = (0..count).map(move |index| self.0.get_child_id(id, index));
        children.filter(|&id| self.0.style(id).expect("node exists").display != Display::None)
    }

    /// Iterator over the node and its parents up to the root.
    pub fn ancestors(&self, id: NodeId) -> impl Iterator<Item = NodeId> {
        std::iter::successors(Some(id), |&id| self.parent(id))
    }

    pub fn root_of(&self, id: NodeId) -> NodeId {
        self.ancestors(id).last().expect("starts with the node")
    }

    /// Get the rect of a node in surface coordinates given its parent's origin coordinates.
    pub fn rect(&self, id: NodeId, parent_origin: Point) -> Rect {
        let layout = self.0.layout(id).expect("node exists");
        let location = Vec2::new(layout.location.x as f64, layout.location.y as f64);
        let size = (layout.size.width as f64, layout.size.height as f64);
        Rect::from_origin_size(parent_origin + location, size)
    }

    /// Get the `rect` of a node without its padding and border.
    fn content_rect(&self, id: NodeId, rect: Rect) -> Rect {
        let layout = self.0.layout(id).expect("node exists");
        let inset = (layout.padding + layout.border).map(f64::from);
        Rect::new(
            rect.x0 + inset.left,
            rect.y0 + inset.top,
            rect.x1 - inset.right,
            rect.y1 - inset.bottom,
        )
    }

    /// Get the rect of a node in surface coordinates. Prefer `rect` when walking down the tree.
    pub fn absolute_rect(&self, id: NodeId) -> Rect {
        let parent = self.parent(id).map(|parent| self.absolute_rect(parent));
        self.rect(id, parent.map_or(Point::ZERO, |rect| rect.origin()))
    }

    /// Compute the path of elements in the tree under `id` that contain `Point`,
    /// from the bottommost to the topmost.
    /// When siblings overlap, it only follows the one painted on top at this position.
    pub fn hit_path(&self, id: NodeId, point: Point) -> Vec<NodeId> {
        let mut path = Vec::new();
        let mut origin = Point::ZERO;
        let mut current = Some(id);
        while let Some(id) = current {
            let rect = self.rect(id, origin);
            if !rect.contains(point) {
                break;
            }
            path.push(id);
            origin = rect.origin();
            // Later children are painted on top so they get the pointer first.
            current =
                (self.children(id).rev()).find(|&child| self.rect(child, origin).contains(point));
        }
        path
    }

    /// Paints `id`, then its children on top of it.
    pub fn paint(&self, context: &mut PaintContext<'_>, id: NodeId, parent_origin: Point) {
        let rect = self.rect(id, parent_origin);
        self.element(id)
            .paint(context, rect, self.content_rect(id, rect));
        for child in self.children(id) {
            self.paint(context, child, rect.origin());
        }
    }

    /// Compute the layout for all nodes under `root` with it at the given logical `size`.
    pub fn compute_layout(
        &mut self,
        root: NodeId,
        size: LogicalSize<f64>,
        scale: f64,
        text: &mut TextContext,
    ) {
        let root_size = taffy::Size {
            width: length(size.width as f32),
            height: length(size.height as f32),
        };
        self.sync_styles(root, Some(root_size));

        let available = taffy::Size {
            width: AvailableSpace::Definite(size.width as f32),
            height: AvailableSpace::Definite(size.height as f32),
        };
        (self.0)
            .compute_layout_with_measure(root, available, |inputs, _, node, style| {
                taffy::compute_leaf_layout(
                    inputs,
                    style,
                    |_, _| 0.0,
                    |known, available| {
                        let Some(node) = node else {
                            return taffy::Size::ZERO;
                        };
                        let mut context = MeasureContext { text, scale };
                        node.element.measure(&mut context, known, available)
                    },
                )
            })
            .expect("layout can't fail");
    }

    /// Copies each node's style property into taffy where it changed.
    /// The given `size` replaces that of the given root node for computing the layout.
    /// TODO: may disappear if we build our own tree instead while still relying on taffy elements inside.
    fn sync_styles(&mut self, id: NodeId, size: Option<taffy::Size<Dimension>>) {
        let mut style = self.style(id).get();
        style.size = size.unwrap_or(style.size);
        if *self.0.style(id).expect("node exists") != style {
            self.0.set_style(id, style).expect("node exists");
        }
        let children = self.0.children(id).expect("node exists");
        if children.is_empty() {
            // Its content might have changed (e.g. a text): taffy must measure it again.
            self.0.mark_dirty(id).expect("node exists");
        }
        for child in children {
            self.sync_styles(child, None);
        }
    }
}
