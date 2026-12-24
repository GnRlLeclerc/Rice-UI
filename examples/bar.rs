//! A top bar with a clock, whose button toggles a second layer: a panel that grabs the keyboard,
//! shows what you type and closes with Escape.
//!
//! Run with `cargo run --example bar`.

use rice_ui::elements::{FocusScope, Item, MouseArea, Rectangle, Text};
use rice_ui::input::{KeyEvent, Keysym};
use rice_ui::render::peniko::Color;
use rice_ui::services::Clock;
use rice_ui::taffy::prelude::*;
use rice_ui::wayland::App;
use rice_ui::{Anchor, KeyboardMode, Layer, LayerLevel, Margins, Property, SharedString, Ui};

const BAR_HEIGHT: u32 = 32;
const BASE: Color = Color::from_rgba8(0x1e, 0x1e, 0x2e, 0xee);
const SURFACE0: Color = Color::from_rgb8(0x31, 0x32, 0x44);
const SURFACE1: Color = Color::from_rgb8(0x45, 0x47, 0x5a);
const ACCENT: Color = Color::from_rgb8(0x89, 0xb4, 0xfa);
const TEXT: Color = Color::from_rgb8(0xcd, 0xd6, 0xf4);
const SUBTEXT: Color = Color::from_rgb8(0xa6, 0xad, 0xc8);

fn main() -> Result<(), rice_ui::wayland::Error> {
    let app = App::new()?;
    let mut ui = Ui::default();
    let panel_open = Property::new(false);
    let clicks = Property::new(0u32);

    // --- Bar ---

    let bar = ui.add_layer(
        Layer::new("rice-bar")
            .anchor(Anchor::TOP | Anchor::LEFT | Anchor::RIGHT)
            .size(None, Some(BAR_HEIGHT))
            .exclusive_zone(BAR_HEIGHT as i32),
        Rectangle::default().color(BASE),
        Style {
            align_items: AlignItems::CENTER,
            padding: length(4.0),
            gap: length(8.0),
            ..Default::default()
        },
    );

    let button = MouseArea::default();
    let hovered = button.hovered.clone();
    button.clicked.on({
        let (clicks, open) = (clicks.clone(), panel_open.clone());
        move |_| {
            clicks.set(clicks.get() + 1);
            open.set(!open.get());
        }
    });
    let button = ui.append(
        bar.root(),
        button,
        Style {
            size: Size {
                width: auto(),
                height: percent(1.0),
            },
            ..Default::default()
        },
    );

    let background = Rectangle::default().radius(6.0);
    background.color.set_binding({
        let (hovered, open) = (hovered.clone(), panel_open.clone());
        move || match (open.get(), hovered.get()) {
            (true, _) => ACCENT,
            (false, true) => SURFACE1,
            (false, false) => SURFACE0,
        }
    });
    let background = ui.append(
        button,
        background,
        Style {
            flex_grow: 1.0,
            align_items: AlignItems::CENTER,
            padding: Rect {
                left: length(12.0),
                right: length(12.0),
                top: zero(),
                bottom: zero(),
            },
            ..Default::default()
        },
    );

    let label = Text::new("");
    label.text.set_binding({
        let clicks = clicks.clone();
        move || format!("rice-ui · clicks: {}", clicks.get()).into()
    });
    label.color.set_binding({
        let open = panel_open.clone();
        move || if open.get() { BASE } else { TEXT }
    });
    ui.append(background, label, Style::default());

    // Spacer, then a status on the right.
    let spacer = Style {
        flex_grow: 1.0,
        ..Default::default()
    };
    ui.append(bar.root(), Item, spacer);
    let status = Text::new("").color(SUBTEXT);
    status.text.set_binding({
        let open = panel_open.clone();
        move || {
            if open.get() {
                "panel open"
            } else {
                "panel closed"
            }
            .into()
        }
    });
    ui.append(bar.root(), status, Style::default());

    let clock = Clock::new(&app.loop_handle());
    let time = Text::new("").color(TEXT);
    time.text.set_binding({
        let time = clock.time.clone();
        move || time.get().strftime("%a %d %b, %H:%M").to_string().into()
    });
    ui.append(bar.root(), time, Style::default());

    // --- Panel: a second layer, created and destroyed with `panel_open` ---

    let layer = Layer::new("rice-panel")
        .level(LayerLevel::Overlay)
        .anchor(Anchor::TOP | Anchor::LEFT)
        .size(Some(320), Some(140))
        .margins(Margins {
            top: 4,
            left: 8,
            ..Default::default()
        })
        .keyboard(KeyboardMode::Exclusive);
    layer.visible.set_binding({
        let open = panel_open.clone();
        move || open.get()
    });
    layer.closed.on({
        let open = panel_open.clone();
        move |_| open.set(false)
    });
    let panel = ui.add_layer(
        layer,
        Rectangle::default()
            .color(BASE)
            .radius(10.0)
            .border(1.0, SURFACE1),
        Style {
            padding: length(16.0),
            ..Default::default()
        },
    );

    let typed = Property::new(SharedString::default());
    let keys = FocusScope::default();
    keys.key_pressed.on({
        let (open, typed) = (panel_open.clone(), typed.clone());
        move |key: KeyEvent| on_key(&key, &open, &typed)
    });
    let keys = ui.append(
        panel.root(),
        keys,
        Style {
            flex_direction: FlexDirection::Column,
            flex_grow: 1.0,
            gap: length(8.0),
            ..Default::default()
        },
    );
    ui.append(
        keys,
        Text::new("Panel").size(18.0).color(TEXT),
        Style::default(),
    );
    let input = Text::new("").color(SUBTEXT);
    input.text.set_binding(move || match typed.get() {
        text if text.is_empty() => "Type something, Escape to close.".into(),
        text => text,
    });
    ui.append(keys, input, Style::default());

    app.run(ui)
}

fn on_key(key: &KeyEvent, open: &Property<bool>, typed: &Property<SharedString>) -> bool {
    match key.keysym {
        Keysym::Escape => open.set(false),
        Keysym::BackSpace => {
            let mut text = typed.get().to_string();
            text.pop();
            typed.set(text.into());
        }
        _ => match &key.text {
            Some(text) if !text.chars().any(char::is_control) => {
                typed.set(format!("{}{text}", typed.get()).into())
            }
            _ => return false,
        },
    }
    true
}
