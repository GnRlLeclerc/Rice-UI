use rice_render::kurbo::Point;
use smithay_client_toolkit::reexports::client::protocol::wl_pointer::WlPointer;
use smithay_client_toolkit::reexports::client::{Connection, QueueHandle};
use smithay_client_toolkit::seat::pointer::{PointerEvent, PointerEventKind, PointerHandler};

use crate::state::AppState;
use rice_core::input::{Event, MouseButton};

impl PointerHandler for AppState {
    fn pointer_frame(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        _: &WlPointer,
        events: &[PointerEvent],
    ) {
        for event in events {
            let position = Point::new(event.position.0, event.position.1);
            let event_out = match &event.kind {
                PointerEventKind::Enter { .. } => Event::PointerMoved(position),
                PointerEventKind::Leave { .. } => Event::PointerLeft,
                PointerEventKind::Motion { .. } => Event::PointerMoved(position),
                PointerEventKind::Press { button, .. } => Event::PointerPressed {
                    position,
                    button: MouseButton::from_evdev(*button),
                },
                PointerEventKind::Release { button, .. } => Event::PointerReleased {
                    position,
                    button: MouseButton::from_evdev(*button),
                },
                PointerEventKind::Axis {
                    horizontal,
                    vertical,
                    ..
                } => Event::Scrolled {
                    position,
                    dx: horizontal.absolute,
                    dy: vertical.absolute,
                },
            };
            self.send_event(&event.surface, event_out);
        }
    }
}
