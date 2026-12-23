use std::cell::RefCell;

use rice_render::kurbo::Rect;
use rice_render::parley::Layout;
use rice_render::peniko::Color;
use rice_render::text::{TextContext, TextStyle, draw_layout};
use taffy::{AvailableSpace, Size};

use crate::{Element, MeasureContext, PaintContext, Property, SharedString};

/// A single-style text, wrapped to its width.
pub struct Text {
    pub text: Property<SharedString>,
    pub size: Property<f32>,
    pub color: Property<Color>,
    cache: RefCell<Option<CachedLayout>>,
}

/// Shaping is the expensive part: keep the layout until the text or its style changes.
struct CachedLayout {
    key: LayoutKey,
    layout: Layout<()>,
}

#[derive(PartialEq)]
struct LayoutKey {
    text: SharedString,
    size: f32,
    scale: f64,
}

impl Text {
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self {
            text: Property::new(text.into()),
            size: Property::new(14.0),
            color: Property::new(Color::BLACK),
            cache: RefCell::default(),
        }
    }

    pub fn size(self, size: f32) -> Self {
        self.size.set(size);
        self
    }

    pub fn color(self, color: Color) -> Self {
        self.color.set(color);
        self
    }

    /// Runs `f` with the layout broken into lines of at most `max_width` logical pixels.
    fn with_layout<R>(
        &self,
        text_context: &mut TextContext,
        scale: f64,
        max_width: Option<f32>,
        f: impl FnOnce(&Layout<()>) -> R,
    ) -> R {
        let key = LayoutKey {
            text: self.text.get(),
            size: self.size.get(),
            scale,
        };
        let mut cache = self.cache.borrow_mut();
        if cache.as_ref().is_none_or(|cached| cached.key != key) {
            let style = TextStyle {
                size: key.size,
                max_width: None,
            };
            let layout = text_context.layout(&key.text, &style, scale as f32);
            *cache = Some(CachedLayout { key, layout });
        }
        let layout = &mut cache.as_mut().expect("just filled").layout;
        // The layout is in physical pixels.
        layout.break_all_lines(max_width.map(|w| w * scale as f32));
        f(layout)
    }
}

impl Element for Text {
    fn measure(
        &self,
        context: &mut MeasureContext<'_>,
        _: Size<Option<f32>>,
        available: Size<AvailableSpace>,
    ) -> Size<f32> {
        let max_width = match available.width {
            AvailableSpace::Definite(width) => Some(width),
            AvailableSpace::MinContent => Some(0.0),
            AvailableSpace::MaxContent => None,
        };
        let scale = context.scale as f32;
        self.with_layout(context.text, context.scale, max_width, |layout| Size {
            // Rounded up so that painting at the (rounded) laid out width doesn't wrap.
            width: (layout.width() / scale).ceil(),
            height: (layout.height() / scale).ceil(),
        })
    }

    fn paint(&self, context: &mut PaintContext<'_>, _: Rect, content_rect: Rect) {
        let PaintContext { scene, text, scale } = context;
        let origin = content_rect.origin().to_vec2() * *scale;
        // 1px of slack: layout rounding can make the rect a bit narrower than the measured text.
        let max_width = content_rect.width() as f32 + 1.0;
        self.with_layout(text, *scale, Some(max_width), |layout| {
            draw_layout(*scene, layout, origin, self.color.get())
        });
    }
}
