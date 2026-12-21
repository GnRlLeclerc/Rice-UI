//! Top bar with a clickable button: layer shell + CPU rendering + text + input.
//!
//! Run with `cargo run --example bar`.

use rice_ui::render::kurbo::{Affine, Point, Rect, RoundedRect, Vec2};
use rice_ui::render::peniko::{Color, Fill};
use rice_ui::render::text::{TextStyle, draw_layout};
use rice_ui::render::{PaintScene, anyrender::AntiAliasing};
use rice_ui::wayland::{
    Anchor, App, Event, Frame, LayerSurfaceOptions, MouseButton, SurfaceContent,
};

const HEIGHT: u32 = 32;
const BACKGROUND: Color = Color::from_rgba8(0x1e, 0x1e, 0x2e, 0xee);
const BUTTON: Color = Color::from_rgb8(0x31, 0x32, 0x44);
const BUTTON_HOVERED: Color = Color::from_rgb8(0x45, 0x47, 0x5a);
const TEXT: Color = Color::from_rgb8(0xcd, 0xd6, 0xf4);

#[derive(Default)]
struct Bar {
    clicks: u32,
    hovered: bool,
    /// Button area in logical pixels, computed at paint time (no layout engine yet).
    button: Rect,
}

impl Bar {
    fn set_hovered(&mut self, position: Option<Point>) -> bool {
        let hovered = position.is_some_and(|p| self.button.contains(p));
        std::mem::replace(&mut self.hovered, hovered) != hovered
    }
}

impl SurfaceContent for Bar {
    fn paint(&mut self, frame: &mut Frame<'_>) {
        let scale = frame.scale;
        let to_physical = Affine::scale(scale);
        let painter = &mut *frame.painter;

        let background = Rect::new(0.0, 0.0, frame.size.width, frame.size.height);
        painter.fill(
            Fill::NonZero,
            to_physical,
            BACKGROUND,
            None,
            &background,
            AntiAliasing::Enabled,
        );

        self.button = Rect::new(8.0, 4.0, 168.0, frame.size.height - 4.0);
        let color = if self.hovered { BUTTON_HOVERED } else { BUTTON };
        let shape = RoundedRect::from_rect(self.button, 6.0);
        painter.fill(
            Fill::NonZero,
            to_physical,
            color,
            None,
            &shape,
            AntiAliasing::Enabled,
        );

        let style = TextStyle {
            size: 14.0,
            color: TEXT,
            max_width: None,
        };
        let label = format!("rice-ui · clicks: {}", self.clicks);
        let layout = frame.text.layout(&label, &style, scale as f32);
        // The layout is in physical pixels: center it in the (scaled) button.
        let origin = Vec2::new(
            self.button.center().x * scale - layout.width() as f64 / 2.0,
            self.button.center().y * scale - layout.height() as f64 / 2.0,
        );
        draw_layout(painter, &layout, origin);
    }

    fn event(&mut self, event: &Event) -> bool {
        match *event {
            Event::PointerEntered(p) | Event::PointerMoved(p) => self.set_hovered(Some(p)),
            Event::PointerLeft => self.set_hovered(None),
            Event::PointerPressed {
                position,
                button: MouseButton::Left,
            } if self.button.contains(position) => {
                self.clicks += 1;
                true
            }
            _ => false,
        }
    }
}

fn main() -> rice_ui::wayland::Result<()> {
    let mut app = App::new()?;
    app.add_layer_surface(
        LayerSurfaceOptions {
            namespace: "rice-bar".into(),
            anchor: Anchor::TOP | Anchor::LEFT | Anchor::RIGHT,
            size: (None, Some(HEIGHT)),
            exclusive_zone: Some(HEIGHT as i32),
            ..Default::default()
        },
        Bar::default(),
    )?;
    app.run()
}
