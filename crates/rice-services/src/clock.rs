use std::time::Duration;

use calloop::LoopHandle;
use calloop::timer::{TimeoutAction, Timer};
use jiff::ZonedDateTime;
use rice_core::Property;

/// Clock service to get the current time.
/// Updates every second.
pub struct Clock {
    /// Date, time and time zone of the system.
    pub time: Property<ZonedDateTime>,
}

impl Clock {
    /// Create a new clock that ticks every second on the given event loop.
    pub fn new<State>(loop_handle: &LoopHandle<'static, State>) -> Self {
        let time = Property::new(ZonedDateTime::now());
        let tick = {
            let time = time.clone();
            move || {
                let now = ZonedDateTime::now();
                let elapsed = Duration::from_nanos(now.subsec_nanosecond() as u64);
                time.set(now);
                TimeoutAction::ToDuration(Duration::from_secs(1) - elapsed)
            }
        };
        (loop_handle.insert_source(Timer::immediate(), move |_, _, _| tick()))
            .expect("adding a timer can't fail");
        Self { time }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clock_ticks() {
        let mut event_loop = calloop::EventLoop::try_new().unwrap();
        let clock = Clock::new(&event_loop.handle());
        let start = clock.time.get();
        // The first tick is immediate, the second one comes with the next second.
        for _ in 0..2 {
            event_loop.dispatch(None, &mut ()).unwrap();
        }
        assert!(clock.time.get().timestamp().as_second() > start.timestamp().as_second());
    }
}
