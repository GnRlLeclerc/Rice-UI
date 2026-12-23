//! The [`Element`] trait, and the built-in elements.

mod focus_scope;
mod item;
mod mouse_area;
mod rectangle;
mod text;

pub use focus_scope::FocusScope;
pub use item::Item;
pub use mouse_area::MouseArea;
pub use rectangle::Rectangle;
pub use text::Text;

use rice_render::anyrender::Scene;
use rice_render::kurbo::{Affine, Rect};
use rice_render::text::TextContext;
use taffy::{AvailableSpace, Size};

use super::input::{KeyEvent, PointerEvent};

/// A node of the UI tree.
/// All state should live in [`Property`](crate::Property) fields.
pub trait Element: 'static {
    /// Paints the element in `rect` (logical pixels, surface coordinates).
    /// `content_rect` is the same rect with the padding cut out, for elements with a content (e.g. text).
    /// Children are painted afterwards on top of it.
    fn paint(&self, context: &mut PaintContext<'_>, rect: Rect, content_rect: Rect) {
        let _ = (context, rect, content_rect);
    }

    /// Returns the size required by the element's content (e.g. text), in logical pixels.
    /// This is not the size of the element itself!
    ///
    /// `known` holds the dimensions that are already decided, by the style or the parent
    /// (e.g. stretched to its height). They include the padding. The size returned for them is ignored,
    /// they are only useful to compute the other one (e.g. to keep the aspect ratio of an image).
    ///
    /// `available` is the space for the content with the padding cut out.
    /// Known dimensions are already taken into account. For the width of a text:
    /// - `Definite`: wrap at this width
    /// - `MaxContent`: as if there was infinite space (never wrap)
    /// - `MinContent`: as narrow as possible (wrap at every word)
    fn measure(
        &self,
        context: &mut MeasureContext<'_>,
        known: Size<Option<f32>>,
        available: Size<AvailableSpace>,
    ) -> Size<f32> {
        let _ = (context, known, available);
        Size::ZERO
    }

    /// Returns `true` if the event was handled.
    /// Handling `Pressed` grabs the pointer until the matching `Released` or `Cancelled`.
    fn pointer_event(&self, event: &PointerEvent) -> bool {
        let _ = event;
        false
    }

    fn accepts_focus(&self) -> bool {
        false
    }

    fn focus_changed(&self, focused: bool) {
        let _ = focused;
    }

    /// Returns `true` if the key was handled. Otherwise it goes to the parent.
    fn key_event(&self, event: &KeyEvent) -> bool {
        let _ = event;
        false
    }
}

/// Shared context for painting elements
pub struct PaintContext<'a> {
    pub scene: &'a mut Scene,
    pub text: &'a mut TextContext,
    /// Logical → physical pixel ratio.
    pub scale: f64,
}

impl PaintContext<'_> {
    /// Transform for shapes given in logical pixels.
    pub fn transform(&self) -> Affine {
        Affine::scale(self.scale)
    }
}

/// Shared context for measuring text layouts
pub struct MeasureContext<'a> {
    pub text: &'a mut TextContext,
    pub scale: f64,
}
