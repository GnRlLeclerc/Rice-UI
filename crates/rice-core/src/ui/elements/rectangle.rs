use rice_render::PaintScene;
use rice_render::anyrender::AntiAliasing;
use rice_render::kurbo::{Rect, RoundedRect, Stroke};
use rice_render::peniko::{Color, Fill};

use crate::{Element, PaintContext, Property};

/// A filled rectangle, with optional rounded corners and border.
pub struct Rectangle {
    pub color: Property<Color>,
    pub radius: Property<f64>,
    pub border_width: Property<f64>,
    pub border_color: Property<Color>,
}

impl Default for Rectangle {
    fn default() -> Self {
        Self {
            color: Property::new(Color::TRANSPARENT),
            radius: Property::new(0.0),
            border_width: Property::new(0.0),
            border_color: Property::new(Color::TRANSPARENT),
        }
    }
}

impl Rectangle {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn color(self, color: Color) -> Self {
        self.color.set(color);
        self
    }

    pub fn radius(self, radius: f64) -> Self {
        self.radius.set(radius);
        self
    }

    pub fn border(self, width: f64, color: Color) -> Self {
        self.border_width.set(width);
        self.border_color.set(color);
        self
    }
}

impl Element for Rectangle {
    fn paint(&self, context: &mut PaintContext<'_>, rect: Rect, _: Rect) {
        let transform = context.transform();
        let radius = self.radius.get();

        let color = self.color.get();
        if color.components[3] > 0.0 {
            let shape = RoundedRect::from_rect(rect, radius);
            context.scene.fill(
                Fill::NonZero,
                transform,
                color,
                None,
                &shape,
                AntiAliasing::Enabled,
            );
        }

        let width = self.border_width.get();
        if width > 0.0 {
            // Strokes are centered on the path: inset it to keep the border inside.
            let shape =
                RoundedRect::from_rect(rect.inset(-width / 2.0), (radius - width / 2.0).max(0.0));
            let brush = self.border_color.get();
            let stroke = Stroke::new(width);
            context.scene.stroke(
                &stroke,
                transform,
                brush,
                None,
                &shape,
                AntiAliasing::Enabled,
            );
        }
    }
}
