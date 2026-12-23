use super::{Property, Tracker};

#[test]
fn binding_follows_dependencies() {
    let a = Property::new(1);
    let b = Property::new(10);
    let sum = Property::new(0);
    sum.set_binding({
        let (a, b) = (a.clone(), b.clone());
        move || a.get() + b.get()
    });
    assert_eq!(sum.get(), 11);
    a.set(2);
    assert_eq!(sum.get(), 12);
    sum.set(0);
    b.set(20);
    assert_eq!(sum.get(), 0, "set() removes the binding");
}

#[test]
fn tracker_sees_changes_through_bindings() {
    let a = Property::new(1);
    let double = Property::new(0);
    double.set_binding({
        let a = a.clone();
        move || a.get() * 2
    });
    let tracker = Tracker::new();
    assert_eq!(tracker.track(|| double.get()), 2);
    assert!(!tracker.is_dirty());
    a.set(1);
    assert!(!tracker.is_dirty(), "same value: no change");
    a.set(5);
    assert!(tracker.is_dirty());
}

#[test]
fn conditional_dependencies() {
    let flag = Property::new(true);
    let a = Property::new(1);
    let b = Property::new(2);
    let pick = Property::new(0);
    pick.set_binding({
        let (flag, a, b) = (flag.clone(), a.clone(), b.clone());
        move || if flag.get() { a.get() } else { b.get() }
    });
    assert_eq!(pick.get(), 1);
    flag.set(false);
    assert_eq!(pick.get(), 2);
    b.set(3);
    assert_eq!(pick.get(), 3);
}

#[test]
#[should_panic(expected = "binding loop")]
fn binding_loop_panics() {
    let a = Property::new(0);
    a.set_binding({
        let a = a.clone();
        move || a.get() + 1
    });
    a.get();
}

#[test]
fn panicking_binding_ends_the_evaluation() {
    let bad = Property::new(0);
    bad.set_binding(|| panic!("oops"));
    let tracker = Tracker::new();
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        tracker.track(|| bad.get());
    }));
    assert!(result.is_err());
    // Nothing is being evaluated anymore: a plain read must not subscribe anyone.
    let other = Property::new(0);
    other.get();
    assert!(other.subscriber_keys().is_empty());
}

#[test]
fn dropped_subscribers_unsubscribe() {
    let source = Property::new(1);
    for _ in 0..100 {
        let reader = Property::new(0);
        reader.set_binding({
            let source = source.clone();
            move || source.get()
        });
        reader.get();
    }
    assert_eq!(source.subscriber_keys().len(), 0);
}

#[test]
fn re_evaluations_do_not_duplicate_edges() {
    let source = Property::new(1);
    let other = Property::new(0);
    let reader = Property::new(0);
    reader.set_binding({
        let (source, other) = (source.clone(), other.clone());
        // Reads `source` twice, and re-evaluates without `source` changing.
        move || source.get() + source.get() + other.get()
    });
    for i in 0..100 {
        other.set(i);
        reader.get();
    }
    assert_eq!(source.subscriber_keys().len(), 1);
}

#[test]
fn set_unsubscribes_from_sources() {
    let source = Property::new(1);
    let reader = Property::new(0);
    reader.set_binding({
        let source = source.clone();
        move || source.get()
    });
    reader.get();
    reader.set(5);
    assert_eq!(source.subscriber_keys().len(), 0);
}

#[test]
fn unchanged_bindings_stop_propagation() {
    let a = Property::new(1);
    let positive = Property::new(false);
    positive.set_binding({
        let a = a.clone();
        move || a.get() > 0
    });
    let tracker = Tracker::new();
    tracker.track(|| positive.get());
    a.set(2);
    assert!(!tracker.is_dirty(), "still positive");
    a.set(-1);
    assert!(tracker.is_dirty());
    tracker.track(|| positive.get());
    a.set(-2);
    assert!(!tracker.is_dirty(), "still negative");
}

#[test]
fn edges_follow_changing_reads() {
    let (flag, a, b) = (Property::new(true), Property::new(1), Property::new(2));
    let pick = Property::new(0);
    pick.set_binding({
        let (flag, a, b) = (flag.clone(), a.clone(), b.clone());
        move || match flag.get() {
            true => a.get() + b.get(),
            false => b.get() + b.get() * 10,
        }
    });
    assert_eq!(pick.get(), 3);
    flag.set(false);
    assert_eq!(pick.get(), 22);
    assert_eq!(a.subscriber_keys().len(), 0);
    assert_eq!(b.subscriber_keys().len(), 1);
    a.set(100);
    assert_eq!(pick.get(), 22, "`a` isn't read anymore");

    let reversed = Property::new(0);
    reversed.set_binding({
        let (flag, a, b) = (flag.clone(), a.clone(), b.clone());
        move || {
            if flag.get() {
                a.get() - b.get()
            } else {
                b.get() - a.get()
            }
        }
    });
    reversed.get();
    flag.set(true);
    reversed.get();
    assert_eq!(a.subscriber_keys().len(), 1);
    assert_eq!(b.subscriber_keys().len(), 2);
}

/// Keys show whether an edge was kept (same key) or created again (new key).
#[test]
fn skipping_a_source_keeps_the_other_edges() {
    let (a, b, c) = (Property::new(1), Property::new(2), Property::new(3));
    let tracker = Tracker::new();
    tracker.track(|| (a.get(), b.get(), c.get()));
    tracker.track(|| (a.get(), c.get()));
    assert_eq!(a.subscriber_keys(), [0]);
    assert!(b.subscriber_keys().is_empty());
    assert_eq!(c.subscriber_keys(), [0]);
}

#[test]
fn nested_evaluations_can_share_a_source() {
    let theme = Property::new(1);
    let text = Property::new(0);
    text.set_binding({
        let theme = theme.clone();
        move || theme.get() * 10
    });
    let tracker = Tracker::new();
    let paint = || tracker.track(|| (text.get(), theme.get()));
    assert_eq!(paint(), (10, 1));
    assert_eq!(theme.subscriber_keys(), [0, 1]);
    // `text` re-evaluates inside of `paint`, before `paint` reads `theme` itself.
    theme.set(2);
    assert_eq!(paint(), (20, 2));
    assert_eq!(theme.subscriber_keys(), [0, 1]);
}

/// `text` starts reading `theme` while `paint` has a note on it, which `text` must ignore.
#[test]
fn nested_evaluations_ignore_the_notes_of_others() {
    let (themed, theme) = (Property::new(false), Property::new(1));
    let text = Property::new(0);
    text.set_binding({
        let (themed, theme) = (themed.clone(), theme.clone());
        move || if themed.get() { theme.get() * 10 } else { 0 }
    });
    let tracker = Tracker::new();
    let paint = || tracker.track(|| (text.get(), theme.get()));
    assert_eq!(paint(), (0, 1));
    themed.set(true);
    assert_eq!(paint(), (10, 1));
    assert_eq!(theme.subscriber_keys(), [0, 1]);
    theme.set(2);
    assert_eq!(paint(), (20, 2));
}

#[test]
fn new_bindings_notify_subscribers() {
    let a = Property::new(1);
    let tracker = Tracker::new();
    tracker.track(|| a.get());
    a.set_binding(|| 2);
    assert!(tracker.is_dirty());
}

/// Checking the sources stops at the first change: the next ones might not be valid anymore.
#[test]
fn sources_after_a_change_are_not_evaluated() {
    let connected = Property::new(true);
    let signal = Property::new(0);
    signal.set_binding({
        let connected = connected.clone();
        move || {
            if connected.get() {
                80
            } else {
                panic!("no signal")
            }
        }
    });
    let label = Property::new(0);
    label.set_binding({
        let connected = connected.clone();
        move || if connected.get() { signal.get() } else { 0 }
    });
    assert_eq!(label.get(), 80);
    connected.set(false);
    assert_eq!(label.get(), 0);
}
