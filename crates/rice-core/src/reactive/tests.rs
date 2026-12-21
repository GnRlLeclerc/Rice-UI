use super::{Callback, Property, Tracker};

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
fn callback() {
    let clicked: Callback<u32, bool> = Callback::default();
    assert!(!clicked.call(1));
    clicked.on(|n| n > 0);
    assert!(clicked.call(1));
}

#[test]
fn panicking_binding_restores_the_current_dependent() {
    let bad = Property::new(0);
    bad.set_binding(|| panic!("oops"));
    let tracker = Tracker::new();
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        tracker.track(|| bad.get());
    }));
    assert!(result.is_err());
    assert!(super::CURRENT.with_borrow(Option::is_none));
}

#[test]
fn dropped_dependents_are_pruned() {
    let source = Property::new(1);
    for _ in 0..100 {
        let reader = Property::new(0);
        reader.set_binding({
            let source = source.clone();
            move || source.get()
        });
        reader.get();
    }
    // Only the last reader can still be listed: it was dropped after its registration.
    assert!(source.dependent_count() <= 1);
}
