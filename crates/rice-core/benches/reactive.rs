//! Cost of dependency tracking, for the two shapes that grow in real UIs:
//! - fan-out: one property read by many bindings (a clock read by every list item),
//!   whose values change or not (e.g. `clock > deadline`);
//! - fan-in: one tracker reading many properties (painting a surface).
//!
//! A frame re-tracks only if the tracker is dirty, like the UI does.
//!
//! Run with `cargo bench -p rice-core`.

use std::time::{Duration, Instant};

use rice_core::{Property, Tracker};

const ROUNDS: u32 = 200;

fn main() {
    report("fan-out: change one source, re-read its n readers", |n| {
        fan_out(n, |s| s + 1)
    });
    report("fan-out, readers' values unchanged", |n| {
        fan_out(n, |s| s / 1_000_000)
    });
    report(
        "fan-in: change one of n properties, re-track all of them",
        fan_in,
    );
}

/// Prints the time per change for a few sizes, keeping the best of 5 runs to filter out noise.
fn report(title: &str, run: impl Fn(usize) -> Duration) {
    println!("{title}");
    for n in [10, 100, 1000, 10_000] {
        let best = (0..5).map(|_| run(n)).min().unwrap();
        println!("  n = {n:>6}: {best:>10.2?} per change");
    }
}

fn fan_out(n: usize, read: fn(u64) -> u64) -> Duration {
    let source = Property::new(0u64);
    let readers: Vec<Property<u64>> = (0..n)
        .map(|_| {
            let reader = Property::new(0);
            let source = source.clone();
            reader.set_binding(move || read(source.get()));
            reader
        })
        .collect();
    let tracker = Tracker::new();
    let frame = || {
        if tracker.is_dirty() {
            tracker.track(|| readers.iter().map(Property::get).sum::<u64>());
        }
    };
    frame();
    let start = Instant::now();
    for i in 0..ROUNDS {
        source.set(i.into());
        frame();
    }
    start.elapsed() / ROUNDS
}

fn fan_in(n: usize) -> Duration {
    let properties: Vec<Property<u64>> = (0..n).map(|_| Property::new(0)).collect();
    let tracker = Tracker::new();
    let frame = || {
        if tracker.is_dirty() {
            tracker.track(|| properties.iter().map(Property::get).sum::<u64>());
        }
    };
    frame();
    let start = Instant::now();
    for i in 0..ROUNDS {
        properties[0].set(i.into());
        frame();
    }
    start.elapsed() / ROUNDS
}
