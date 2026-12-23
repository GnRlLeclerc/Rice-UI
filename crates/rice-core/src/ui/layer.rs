//! Layer shell surfaces

use crate::{Callback, Property};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LayerLevel {
    Background,
    Bottom,
    #[default]
    Top,
    Overlay,
}

bitflags::bitflags! {
    /// Screen edges a layer is attached to.
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
    pub struct Anchor: u8 {
        const TOP = 1;
        const BOTTOM = 1 << 1;
        const LEFT = 1 << 2;
        const RIGHT = 1 << 3;
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum KeyboardMode {
    /// Never receives keyboard focus.
    #[default]
    None,
    /// Grabs the keyboard while visible (launchers, lock screens...).
    Exclusive,
    /// Gets focus like a normal window, e.g. when clicked.
    OnDemand,
}

/// Margins in logical pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Margins {
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
    pub left: i32,
}

/// A layer shell surface.
pub struct Layer {
    pub namespace: String,
    pub visible: Property<bool>,
    pub level: Property<LayerLevel>,
    pub anchor: Property<Anchor>,
    /// Requested logical size.
    /// `None` stretches between the anchored opposite edges, or picks a default size without them.
    pub width: Property<Option<u32>>,
    pub height: Property<Option<u32>>,
    pub margins: Property<Margins>,
    /// Space reserved for the layer along its edge, in logical pixels.
    pub exclusive_zone: Property<i32>,
    pub keyboard: Property<KeyboardMode>,
    /// The compositor closed the layer (e.g. its screen was unplugged), while still `visible`.
    /// It comes back the next time that it is shown or changed.
    pub closed: Callback,
}

/// A snapshot of a [`Layer`]'s properties for the platform to apply
/// changes that occurred during an event loop iteration.
#[derive(Debug, Clone, PartialEq)]
pub struct LayerConfig {
    pub visible: bool,
    pub level: LayerLevel,
    pub anchor: Anchor,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub margins: Margins,
    pub exclusive_zone: i32,
    pub keyboard: KeyboardMode,
}

impl Layer {
    pub fn new(namespace: impl Into<String>) -> Self {
        Self {
            namespace: namespace.into(),
            visible: Property::new(true),
            level: Property::default(),
            anchor: Property::default(),
            width: Property::default(),
            height: Property::default(),
            margins: Property::default(),
            exclusive_zone: Property::default(),
            keyboard: Property::default(),
            closed: Callback::default(),
        }
    }

    // ************************************************* //
    //                       BUILDERS                    //
    // ************************************************* //

    pub fn level(self, level: LayerLevel) -> Self {
        self.level.set(level);
        self
    }

    pub fn anchor(self, anchor: Anchor) -> Self {
        self.anchor.set(anchor);
        self
    }

    pub fn size(self, width: Option<u32>, height: Option<u32>) -> Self {
        self.width.set(width);
        self.height.set(height);
        self
    }

    pub fn margins(self, margins: Margins) -> Self {
        self.margins.set(margins);
        self
    }

    pub fn exclusive_zone(self, zone: i32) -> Self {
        self.exclusive_zone.set(zone);
        self
    }

    pub fn keyboard(self, mode: KeyboardMode) -> Self {
        self.keyboard.set(mode);
        self
    }

    pub fn config(&self) -> LayerConfig {
        LayerConfig {
            visible: self.visible.get(),
            level: self.level.get(),
            anchor: self.anchor.get(),
            width: self.width.get(),
            height: self.height.get(),
            margins: self.margins.get(),
            exclusive_zone: self.exclusive_zone.get(),
            keyboard: self.keyboard.get(),
        }
    }
}
