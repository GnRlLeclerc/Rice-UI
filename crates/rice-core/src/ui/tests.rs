use std::rc::Rc;

use dpi::LogicalSize;
use rice_render::kurbo::{Affine, Point};
use rice_render::peniko::Color;
use rice_render::text::TextContext;
use rice_render::{CpuRenderer, ImageRenderer};
use taffy::prelude::*;

use crate::elements::{FocusScope, Item, MouseArea, Text};
use crate::input::{Event, KeyEvent, KeyState, Keysym, MouseButton};
use crate::{Element, Layer, MeasureContext, Property, Tracker, Ui};

fn fixed(width: f32, height: f32) -> Style {
    Style {
        size: Size {
            width: length(width),
            height: length(height),
        },
        ..Default::default()
    }
}

fn press(ui: &mut Ui, surface: crate::SurfaceId, x: f64, y: f64) {
    let event = Event::PointerPressed {
        position: Point::new(x, y),
        button: MouseButton::Left,
    };
    ui.handle_event(surface, event);
}

fn release(ui: &mut Ui, surface: crate::SurfaceId, x: f64, y: f64) {
    let event = Event::PointerReleased {
        position: Point::new(x, y),
        button: MouseButton::Left,
    };
    ui.handle_event(surface, event);
}

#[test]
fn pointer_routing() {
    let mut ui = Ui::default();
    let surface = ui.add_layer(Layer::new("test"), Item, Style::default());
    let area = MouseArea::default();
    let (hovered, clicks) = (area.hovered.clone(), Property::new(0));
    area.clicked.on({
        let clicks = clicks.clone();
        move |_| clicks.set(clicks.get() + 1)
    });
    // Second child of a row: its x is offset by the first one.
    ui.append(surface.root(), Item, fixed(20.0, 20.0));
    ui.append(surface.root(), area, fixed(50.0, 20.0));
    ui.render(surface, LogicalSize::new(100.0, 100.0), 1.0);

    ui.handle_event(surface, Event::PointerMoved(Point::new(10.0, 10.0)));
    assert!(!hovered.get(), "over the first child");
    ui.handle_event(surface, Event::PointerMoved(Point::new(30.0, 10.0)));
    assert!(hovered.get());

    press(&mut ui, surface, 30.0, 10.0);
    release(&mut ui, surface, 30.0, 10.0);
    assert_eq!(clicks.get(), 1);

    // Released outside: not a click.
    press(&mut ui, surface, 30.0, 10.0);
    release(&mut ui, surface, 90.0, 90.0);
    assert_eq!(clicks.get(), 1);

    ui.handle_event(surface, Event::PointerLeft);
    assert!(!hovered.get());
}

/// The element keeps the grab until the button that started it is released.
#[test]
fn other_buttons_do_not_end_the_grab() {
    let mut ui = Ui::default();
    let surface = ui.add_layer(Layer::new("test"), Item, Style::default());
    let area = MouseArea::default();
    let (pressed, clicks) = (area.pressed.clone(), Property::new(Vec::new()));
    area.clicked.on({
        let clicks = clicks.clone();
        move |button| clicks.set([clicks.get(), vec![button]].concat())
    });
    ui.append(surface.root(), area, fixed(50.0, 20.0));
    ui.render(surface, LogicalSize::new(100.0, 100.0), 1.0);

    // The right button is clicked over the element, then outside of it.
    for x in [10.0, 90.0] {
        clicks.set(Vec::new());
        press(&mut ui, surface, 10.0, 10.0);
        let (position, button) = (Point::new(x, 10.0), MouseButton::Right);
        ui.handle_event(surface, Event::PointerPressed { position, button });
        ui.handle_event(surface, Event::PointerReleased { position, button });
        assert!(pressed.get(), "still held by the left button");
        release(&mut ui, surface, 10.0, 10.0);
        assert!(!pressed.get());
        assert_eq!(clicks.get(), [MouseButton::Left]);
    }
}

/// The release can be missed, e.g. if the surface is hidden while the button is held.
#[test]
fn pressing_again_after_a_missed_release() {
    let mut ui = Ui::default();
    let surface = ui.add_layer(Layer::new("test"), Item, Style::default());
    let (a, b) = (MouseArea::default(), MouseArea::default());
    let pressed = [a.pressed.clone(), b.pressed.clone()];
    ui.append(surface.root(), a, fixed(50.0, 20.0));
    ui.append(surface.root(), b, fixed(50.0, 20.0));
    ui.render(surface, LogicalSize::new(100.0, 100.0), 1.0);
    press(&mut ui, surface, 10.0, 10.0);
    press(&mut ui, surface, 60.0, 10.0);
    assert_eq!(pressed.map(|pressed| pressed.get()), [false, true]);
}

#[test]
fn keys_go_to_the_focused_scope() {
    let mut ui = Ui::default();
    let surface = ui.add_layer(Layer::new("test"), Item, Style::default());
    let scope = FocusScope::default();
    let (focused, last_key) = (scope.focused.clone(), Property::new(None));
    scope.key_pressed.on({
        let last_key = last_key.clone();
        move |key: KeyEvent| {
            last_key.set(Some(key.keysym));
            true
        }
    });
    ui.append(surface.root(), scope, fixed(50.0, 50.0));
    ui.render(surface, LogicalSize::new(100.0, 100.0), 1.0);

    ui.handle_event(surface, Event::KeyboardEntered);
    assert!(focused.get(), "the first focusable element gets the focus");

    let key = KeyEvent {
        keysym: Keysym::Escape,
        text: None,
        state: KeyState::Pressed,
    };
    ui.handle_event(surface, Event::Key(key));
    assert_eq!(last_key.get(), Some(Keysym::Escape));
}

#[test]
fn redraw_tracking() {
    let mut ui = Ui::default();
    let surface = ui.add_layer(Layer::new("test"), Item, Style::default());
    let text = Text::new("hello");
    let content = text.text.clone();
    ui.append(surface.root(), text, Style::default());

    assert!(ui.needs_redraw(surface));
    ui.render(surface, LogicalSize::new(100.0, 100.0), 1.0);
    assert!(!ui.needs_redraw(surface));
    content.set("world".into());
    assert!(ui.needs_redraw(surface));
}

/// E.g. a clock that ticks every second but displays minutes.
#[test]
fn unchanged_texts_do_not_redraw() {
    let mut ui = Ui::default();
    let surface = ui.add_layer(Layer::new("test"), Item, Style::default());
    let (seconds, text) = (Property::new(0), Text::new(""));
    text.text.set_binding({
        let seconds = seconds.clone();
        move || format!("{} min", seconds.get() / 60).into()
    });
    ui.append(surface.root(), text, Style::default());
    ui.render(surface, LogicalSize::new(100.0, 100.0), 1.0);

    for second in 1..60 {
        seconds.set(second);
        assert!(!ui.needs_redraw(surface));
    }
    seconds.set(60);
    assert!(ui.needs_redraw(surface));
}

#[test]
fn layer_config_changes() {
    let mut ui = Ui::default();
    let surface = ui.add_layer(Layer::new("test"), Item, Style::default());
    assert!(ui.next_dirty_layer().is_some(), "first call");
    assert!(ui.next_dirty_layer().is_none(), "nothing changed");
    ui.layer(surface).visible.set(false);
    let (id, config) = ui.next_dirty_layer().expect("visibility changed");
    assert_eq!(id, surface);
    assert!(!config.visible);
}

/// E.g. a tooltip shown while an element of a panel is hovered, when the panel gets hidden.
#[test]
fn applying_a_layer_can_change_a_previous_one() {
    let mut ui = Ui::default();
    let hovered = Property::new(true);
    let tooltip = Layer::new("tooltip");
    tooltip.visible.set_binding({
        let hovered = hovered.clone();
        move || hovered.get()
    });
    let tooltip = ui.add_layer(tooltip, Item, Style::default());
    let panel = ui.add_layer(Layer::new("panel"), Item, Style::default());
    while ui.next_dirty_layer().is_some() {}

    ui.layer(panel).visible.set(false);
    assert_eq!(ui.next_dirty_layer().map(|(id, _)| id), Some(panel));
    hovered.set(false);
    assert_eq!(ui.next_dirty_layer().map(|(id, _)| id), Some(tooltip));
    assert!(ui.next_dirty_layer().is_none());
}

#[test]
fn append_only_dirties_its_surface() {
    let mut ui = Ui::default();
    let a = ui.add_layer(Layer::new("a"), Item, Style::default());
    let b = ui.add_layer(Layer::new("b"), Item, Style::default());
    ui.render(a, LogicalSize::new(100.0, 100.0), 1.0);
    ui.render(b, LogicalSize::new(100.0, 100.0), 1.0);

    let child = ui.append(a.root(), Item, Style::default());
    ui.append(child, Item, Style::default());
    assert!(ui.needs_redraw(a));
    assert!(!ui.needs_redraw(b));
}

#[test]
fn changed_texts_are_measured_again() {
    let mut ui = Ui::default();
    let layer = ui.add_layer(Layer::new("test"), Item, Style::default());
    let text = Text::new("");
    let content = text.text.clone();
    let node = ui.append(layer.root(), text, Style::default());
    let mut width = 0.0;
    for longer in ["a", "a longer text", "an even longer text"] {
        content.set(longer.into());
        assert!(ui.needs_redraw(layer));
        ui.render(layer, LogicalSize::new(500.0, 100.0), 1.0);
        let previous = std::mem::replace(&mut width, ui.tree.absolute_rect(node).width());
        assert!(width > previous, "{longer:?}: {previous} -> {width}");
    }
}

#[test]
fn text_color_does_not_affect_layout() {
    let text = Text::new("hello");
    let layout = Tracker::new();
    layout.track(|| {
        let mut context = MeasureContext {
            text: &mut TextContext::default(),
            scale: 1.0,
        };
        text.measure(&mut context, Size::NONE, Size::MAX_CONTENT)
    });
    text.color.set(Color::WHITE);
    assert!(!layout.is_dirty());
    text.size.set(20.0);
    assert!(layout.is_dirty());
}

/// The first pixels painted when moving from the top-left corner, on each axis.
fn painted_from(ui: &mut Ui, surface: crate::SurfaceId) -> Option<(usize, usize)> {
    let mut buffer = vec![0; 200 * 100 * 4];
    let scene = ui.render(surface, LogicalSize::new(200.0, 100.0), 1.0);
    CpuRenderer::new(200, 100).render(
        |painter| scene.replay(painter, Affine::IDENTITY),
        &mut buffer,
    );
    let painted = (0..200 * 100).filter(|pixel| buffer[pixel * 4 + 3] > 0);
    let positions: Vec<_> = painted.map(|pixel| (pixel % 200, pixel / 200)).collect();
    let x = positions.iter().map(|(x, _)| *x).min()?;
    let y = positions.iter().map(|(_, y)| *y).min()?;
    Some((x, y))
}

#[test]
fn texts_stay_inside_their_padding() {
    let mut ui = Ui::default();
    let surface = ui.add_layer(Layer::new("test"), Item, Style::default());
    let text = Text::new("a text that needs several lines");
    let style = Style {
        padding: length(30.0),
        align_self: Some(AlignSelf::START),
        ..Default::default()
    };
    let node = ui.append(surface.root(), text, style);
    let (x, y) = painted_from(&mut ui, surface).unwrap();
    assert!(x >= 30 && y >= 30, "painted from ({x}, {y})");
    let one_line = 60.0 + 20.0;
    assert!(ui.tree.absolute_rect(node).height() > one_line);
}

#[test]
fn undisplayed_elements_are_ignored() {
    let mut ui = Ui::default();
    let surface = ui.add_layer(Layer::new("test"), Item, Style::default());
    let hidden = Style {
        display: Display::None,
        ..Default::default()
    };
    let group = ui.append(surface.root(), Item, hidden);
    ui.append(group, Text::new("hidden"), Style::default());
    let scope = FocusScope::default();
    let focused = scope.focused.clone();
    ui.append(group, scope, fixed(10.0, 10.0));

    assert_eq!(painted_from(&mut ui, surface), None);
    ui.handle_event(surface, Event::KeyboardEntered);
    assert!(!focused.get());
}

/// E.g. when a click hides the surface: the release never comes.
#[test]
fn leaving_the_surface_cancels_the_press() {
    let mut ui = Ui::default();
    let surface = ui.add_layer(Layer::new("test"), Item, Style::default());
    let area = MouseArea::default();
    let (pressed, clicked) = (area.pressed.clone(), Property::new(false));
    area.clicked.on({
        let clicked = clicked.clone();
        move |_| clicked.set(true)
    });
    ui.append(surface.root(), area, fixed(50.0, 20.0));
    ui.render(surface, LogicalSize::new(100.0, 100.0), 1.0);
    press(&mut ui, surface, 10.0, 10.0);
    assert!(pressed.get());
    ui.handle_event(surface, Event::PointerLeft);
    assert!(!pressed.get());
    assert!(!clicked.get());
}

#[test]
fn removed_subtrees_are_freed() {
    let mut ui = Ui::default();
    let surface = ui.add_layer(Layer::new("test"), Item, Style::default());
    let parent = ui.append(surface.root(), Item, Style::default());
    // Only the child's binding holds `alive`.
    let (text, alive) = (Text::new(""), Rc::new(()));
    text.text.set_binding({
        let alive = alive.clone();
        move || format!("{alive:?}").into()
    });
    ui.append(parent, text, Style::default());
    assert!(painted_from(&mut ui, surface).is_some());
    assert_eq!(Rc::strong_count(&alive), 2);

    ui.remove(parent);
    assert!(ui.needs_redraw(surface));
    assert_eq!(painted_from(&mut ui, surface), None);
    assert_eq!(Rc::strong_count(&alive), 1);
}

#[test]
fn removed_elements_lose_the_pointer() {
    let mut ui = Ui::default();
    let surface = ui.add_layer(Layer::new("test"), MouseArea::default(), Style::default());
    let parent = ui.append(surface.root(), Item, fixed(50.0, 20.0));
    let area = MouseArea::default();
    let (hovered, pressed) = (area.hovered.clone(), area.pressed.clone());
    ui.append(parent, area, fixed(50.0, 20.0));
    ui.render(surface, LogicalSize::new(100.0, 100.0), 1.0);
    let moved = Event::PointerMoved(Point::new(10.0, 10.0));
    ui.handle_event(surface, moved.clone());
    press(&mut ui, surface, 10.0, 10.0);
    assert!(hovered.get() && pressed.get());

    ui.remove(parent);
    assert!(!hovered.get() && !pressed.get());
    // Nothing remembers the removed elements.
    ui.handle_event(surface, moved);
    release(&mut ui, surface, 10.0, 10.0);
}

#[test]
fn removing_an_element_does_not_affect_the_others() {
    let mut ui = Ui::default();
    let surface = ui.add_layer(Layer::new("test"), Item, Style::default());
    let (area, scope) = (MouseArea::default(), FocusScope::default());
    let (pressed, focused) = (area.pressed.clone(), scope.focused.clone());
    let scope = ui.append(surface.root(), scope, fixed(50.0, 20.0));
    ui.append(scope, area, fixed(50.0, 20.0));
    let other = ui.append(surface.root(), Item, fixed(50.0, 20.0));
    ui.render(surface, LogicalSize::new(100.0, 100.0), 1.0);
    press(&mut ui, surface, 10.0, 10.0);

    ui.remove(other);
    assert!(pressed.get() && focused.get());
}

#[test]
fn removed_elements_give_the_focus_to_their_parent() {
    let mut ui = Ui::default();
    let surface = ui.add_layer(Layer::new("test"), Item, Style::default());
    let (outer, inner) = (FocusScope::default(), FocusScope::default());
    let focused = [outer.focused.clone(), inner.focused.clone()];
    let outer = ui.append(surface.root(), outer, fixed(50.0, 20.0));
    let group = ui.append(outer, Item, fixed(50.0, 20.0));
    ui.append(group, inner, fixed(50.0, 20.0));
    ui.render(surface, LogicalSize::new(100.0, 100.0), 1.0);
    press(&mut ui, surface, 10.0, 10.0);
    assert_eq!(focused.each_ref().map(Property::get), [false, true]);

    ui.remove(group);
    assert_eq!(focused.each_ref().map(Property::get), [true, false]);
    ui.remove(outer);
    assert_eq!(focused.each_ref().map(Property::get), [false, false]);
}

#[test]
#[should_panic(expected = "root")]
fn roots_cannot_be_removed() {
    let mut ui = Ui::default();
    let surface = ui.add_layer(Layer::new("test"), Item, Style::default());
    ui.remove(surface.root());
}
