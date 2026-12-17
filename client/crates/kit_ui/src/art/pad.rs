//! Outline glyphs for the controller buttons that the Input settings show in the Controller
//! column, one per `PadButton` in the order of `PadButton::ALL`.
//!
//! The buttons are drawn by where they are, not by any maker's marks: the four face buttons
//! are a diamond of rings with the pressed one filled, and the d-pad is a cross with the
//! pressed arm filled. Shoulders, triggers and sticks carry an L or R drawn in strokes, and
//! the two center buttons are a menu's three bars and two overlapping windows.

use kit_base::atlas::IconId;
use kit_base::atlas::artwork::{Artwork, Fill, Outline, Shape};

use crate::input::PadButton;
use crate::widgets::icons::{PAD_SIDE, pad_icon};

const BOX_24: [f32; 4] = [0.0, 0.0, 24.0, 24.0];
/// The outline width of every controller glyph, the width of the settings section glyphs.
const LINE: f32 = 1.5;

const fn line(data: &'static str) -> Shape {
    Shape {
        data,
        fill: None,
        stroke: Some(Outline { width: LINE }),
        rotate: None,
    }
}

/// A shape filled and outlined, so that a filled part keeps the outline's size.
const fn solid(data: &'static str) -> Shape {
    Shape {
        data,
        fill: Some(Fill {
            ink: 1.0,
            even_odd: false,
        }),
        stroke: Some(Outline { width: LINE }),
        rotate: None,
    }
}

const fn glyph(button: PadButton, shapes: &'static [Shape]) -> Artwork {
    let icon: IconId = pad_icon(button);
    Artwork {
        icon,
        size: PAD_SIDE,
        view: BOX_24,
        shapes,
    }
}

/// The d-pad's cross.
const CROSS: Shape = line("M9 3H15V9H21V15H15V21H9V15H3V9H9Z");
/// The face buttons' four rings: north, east, south and west.
const RINGS: Shape = line(
    "M12 1.8A3.2 3.2 0 1 0 12 8.2A3.2 3.2 0 1 0 12 1.8Z \
     M19 8.8A3.2 3.2 0 1 0 19 15.2A3.2 3.2 0 1 0 19 8.8Z \
     M12 15.8A3.2 3.2 0 1 0 12 22.2A3.2 3.2 0 1 0 12 15.8Z \
     M5 8.8A3.2 3.2 0 1 0 5 15.2A3.2 3.2 0 1 0 5 8.8Z",
);
/// A shoulder button: a wide, flat pill.
const BUMPER: Shape = line("M8 5.5H16A6.5 6.5 0 0 1 16 18.5H8A6.5 6.5 0 0 1 8 5.5Z");
/// A trigger: a tall shape with a rounded top.
const TRIGGER: Shape = line("M4.5 21.5V10A7.5 7 0 0 1 19.5 10V21.5Z");
/// A stick's cap, seen from above, and a center button's rim.
const DISC: Shape = line("M12 2.5A9.5 9.5 0 1 0 12 21.5A9.5 9.5 0 1 0 12 2.5Z");
/// The letters L and R, 6 units tall, centered in the pill and the disc.
const L_MID: Shape = line("M10.5 9V15H14");
const R_MID: Shape = line("M10 15V9H12.8A1.8 1.8 0 0 1 12.8 12.6H10M12.6 12.6L14.4 15");
/// The same letters lower down, in the wide part of a trigger.
const L_LOW: Shape = line("M10.5 11V17H14");
const R_LOW: Shape = line("M10 17V11H12.8A1.8 1.8 0 0 1 12.8 14.6H10M12.6 14.6L14.4 17");

/// Every controller glyph, in the order of `PadButton::ALL` and so in id order.
pub const ALL: [Artwork; 16] = [
    glyph(
        PadButton::South,
        &[
            RINGS,
            solid("M12 15.8A3.2 3.2 0 1 0 12 22.2A3.2 3.2 0 1 0 12 15.8Z"),
        ],
    ),
    glyph(
        PadButton::East,
        &[
            RINGS,
            solid("M19 8.8A3.2 3.2 0 1 0 19 15.2A3.2 3.2 0 1 0 19 8.8Z"),
        ],
    ),
    glyph(
        PadButton::West,
        &[
            RINGS,
            solid("M5 8.8A3.2 3.2 0 1 0 5 15.2A3.2 3.2 0 1 0 5 8.8Z"),
        ],
    ),
    glyph(
        PadButton::North,
        &[
            RINGS,
            solid("M12 1.8A3.2 3.2 0 1 0 12 8.2A3.2 3.2 0 1 0 12 1.8Z"),
        ],
    ),
    glyph(PadButton::LeftShoulder, &[BUMPER, L_MID]),
    glyph(PadButton::RightShoulder, &[BUMPER, R_MID]),
    glyph(PadButton::LeftTrigger, &[TRIGGER, L_LOW]),
    glyph(PadButton::RightTrigger, &[TRIGGER, R_LOW]),
    glyph(
        PadButton::Start,
        &[DISC, line("M7.5 8.5H16.5M7.5 12H16.5M7.5 15.5H16.5")],
    ),
    glyph(
        PadButton::Select,
        &[
            DISC,
            line("M6.5 7.5H13.5V13.5H6.5ZM10.5 13.5V16.5H17.5V10.5H13.5"),
        ],
    ),
    glyph(PadButton::DPadUp, &[CROSS, solid("M9 3H15V9H9Z")]),
    glyph(PadButton::DPadDown, &[CROSS, solid("M9 15H15V21H9Z")]),
    glyph(PadButton::DPadLeft, &[CROSS, solid("M3 9H9V15H3Z")]),
    glyph(PadButton::DPadRight, &[CROSS, solid("M15 9H21V15H15Z")]),
    glyph(PadButton::LeftStick, &[DISC, L_MID]),
    glyph(PadButton::RightStick, &[DISC, R_MID]),
];
