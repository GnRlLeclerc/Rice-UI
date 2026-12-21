//! Text layout and drawing

use anyrender::{AntiAliasing, Glyph, GlyphPixelSnap, PaintScene};
use kurbo::{Affine, Vec2};
use parley::{FontContext, Layout, LayoutContext, PositionedLayoutItem, StyleProperty};
use peniko::{Color, Fill};

/// Text brush for [`parley::Layout`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TextBrush(pub Color);

impl Default for TextBrush {
    fn default() -> Self {
        Self(Color::BLACK)
    }
}

/// Shared font database and layout scratch space.
#[derive(Default)]
pub struct TextContext {
    pub fonts: FontContext,
    pub layouts: LayoutContext<TextBrush>,
}

/// A single-style text request.
pub struct TextStyle {
    pub size: f32,
    pub color: Color,
    pub max_width: Option<f32>,
}

impl TextContext {
    pub fn new() -> Self {
        Self::default()
    }

    /// Lays out `text` in physical pixels (`scale` is the surface scale factor).
    pub fn layout(&mut self, text: &str, style: &TextStyle, scale: f32) -> Layout<TextBrush> {
        let mut builder = self
            .layouts
            .ranged_builder(&mut self.fonts, text, scale, true);
        builder.push_default(StyleProperty::FontSize(style.size));
        builder.push_default(StyleProperty::Brush(TextBrush(style.color)));
        let mut layout = builder.build(text);
        layout.break_all_lines(style.max_width.map(|w| w * scale));
        layout
    }
}

/// Draws a laid-out text with its top-left corner at `origin` (physical pixels).
pub fn draw_layout(painter: &mut impl PaintScene, layout: &Layout<TextBrush>, origin: Vec2) {
    let transform = Affine::translate(origin);
    for line in layout.lines() {
        for item in line.items() {
            let PositionedLayoutItem::GlyphRun(glyph_run) = item else {
                continue;
            };
            let run = glyph_run.run();
            let synthesis = run.synthesis();
            // Faux italic for fonts without an italic face.
            let glyph_transform = synthesis
                .skew()
                .map(|angle| Affine::skew(angle.to_radians().tan() as f64, 0.0));
            // Faux bold for fonts without a bold face.
            let embolden = match synthesis.embolden() {
                true => Vec2::splat(run.font_size() as f64 / 48.0),
                false => Vec2::ZERO,
            };
            let glyphs = glyph_run.positioned_glyphs().map(|g| Glyph {
                id: g.id,
                x: g.x,
                y: g.y,
            });
            painter.draw_glyphs(
                run.font(),
                run.font_size(),
                GlyphPixelSnap::Hinted,
                bytemuck::cast_slice(run.normalized_coords()),
                embolden,
                Fill::NonZero,
                glyph_run.style().brush.0,
                1.0,
                transform,
                glyph_transform,
                glyphs,
                AntiAliasing::Enabled,
            );
        }
    }
}
