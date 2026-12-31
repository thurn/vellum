//! The glyphs of the tiles that mark an ability a permanent gained or lost (`table::badges`),
//! one per `AbilityIcon` in the order of `AbilityIcon::ALL`.
//!
//! MTG Arena marks an ability with a small tile at the card's lower left. The tile's place and
//! meaning are Arena's, and the drawings are Vellum's own.

use kit_base::atlas::artwork::{Artwork, Fill, Outline, Shape};

use crate::widgets::icons::{AbilityIcon, LOCK_SIDE};

const BOX_16: [f32; 4] = [0.0, 0.0, 16.0, 16.0];

const fn shape(data: &'static str, even_odd: bool) -> Shape {
    Shape {
        data,
        fill: Some(Fill { ink: 1.0, even_odd }),
        stroke: None,
        rotate: None,
    }
}

const fn filled(data: &'static str) -> Shape {
    shape(data, false)
}

/// A filled shape whose inner outlines are holes.
const fn pierced(data: &'static str) -> Shape {
    shape(data, true)
}

const fn stroked(data: &'static str, width: f32) -> Shape {
    Shape {
        data,
        fill: None,
        stroke: Some(Outline { width }),
        rotate: None,
    }
}

const fn glyph(ability: AbilityIcon, shapes: &'static [Shape]) -> Artwork {
    Artwork {
        icon: ability.id(),
        size: LOCK_SIDE,
        view: BOX_16,
        shapes,
    }
}

/// Every ability glyph, in the order of `AbilityIcon::ALL` and so in id order.
pub const ALL: [Artwork; AbilityIcon::ALL.len()] = [
    glyph(
        AbilityIcon::Flying,
        &[filled(
            "M1.5 2.5 C7 2.5 13 4 14.5 13.5 C12.8 11.8 11.2 11.2 9.6 11.4 C9 10 7.8 9.3 6.4 9.3 C6 7.9 5 7 3.7 6.8 C3.3 5.2 2.6 3.8 1.5 2.5 Z",
        )],
    ),
    glyph(
        AbilityIcon::Reach,
        &[filled(
            "M2.5 1.5 H13.5 V3.6 H2.5 Z M8 4.6 L13 10 H9.8 V14.6 H6.2 V10 H3 Z",
        )],
    ),
    glyph(
        AbilityIcon::FirstStrike,
        &[filled(
            "M14.2 1.8 L13.6 5 L7.4 11.2 L4.8 8.6 L11 2.4 Z M3.4 8.4 L7.6 12.6 L6.3 13.9 L2.1 9.7 Z M3.5 11.5 L4.5 12.5 L2.7 14.3 L1.7 13.3 Z",
        )],
    ),
    glyph(
        AbilityIcon::DoubleStrike,
        &[stroked(
            "M13.5 2.5 L4.5 11.5 M2.5 2.5 L11.5 11.5 M2.2 9.2 L6.8 13.8 M13.8 9.2 L9.2 13.8 M4 12 L2 14 M12 12 L14 14",
            1.7,
        )],
    ),
    glyph(
        AbilityIcon::Vigilance,
        &[pierced(
            "M0.8 8 C4 2.6 12 2.6 15.2 8 C12 13.4 4 13.4 0.8 8 Z M8 4.8 A3.2 3.2 0 1 0 8 11.2 A3.2 3.2 0 1 0 8 4.8 Z M8 6.4 A1.6 1.6 0 1 1 8 9.6 A1.6 1.6 0 1 1 8 6.4 Z",
        )],
    ),
    glyph(
        AbilityIcon::Haste,
        &[stroked("M2.5 3 L7.5 8 L2.5 13 M8.5 3 L13.5 8 L8.5 13", 2.4)],
    ),
    glyph(
        AbilityIcon::Trample,
        &[filled(
            "M5.8 1 H10.2 V6.6 H13.8 L8 13 L2.2 6.6 H5.8 Z M0.8 12.6 H4.6 V14.8 H0.8 Z M11.4 12.6 H15.2 V14.8 H11.4 Z",
        )],
    ),
    glyph(
        AbilityIcon::Menace,
        &[pierced(
            "M2 1 C2.5 3.6 4 4.6 5.5 4.6 H10.5 C12 4.6 13.5 3.6 14 1 C15.2 4.6 14.2 7.4 12.6 8.4 C12 12 10 14.8 8 14.8 C6 14.8 4 12 3.4 8.4 C1.8 7.4 0.8 4.6 2 1 Z M4.8 7.4 L7.2 9.2 L5.4 10.2 Z M11.2 7.4 L8.8 9.2 L10.6 10.2 Z",
        )],
    ),
    glyph(
        AbilityIcon::Lifelink,
        &[filled(
            "M8 14.4 C3 10.4 1.2 7.8 1.2 5.3 A3.5 3.5 0 0 1 8 4 A3.5 3.5 0 0 1 14.8 5.3 C14.8 7.8 13 10.4 8 14.4 Z",
        )],
    ),
    glyph(
        AbilityIcon::Deathtouch,
        &[pierced(
            "M8 1.2 C4 1.2 1.8 3.8 1.8 7 C1.8 9.2 2.9 10.6 4.5 11.4 V14.6 H11.5 V11.4 C13.1 10.6 14.2 9.2 14.2 7 C14.2 3.8 12 1.2 8 1.2 Z M5.4 5.6 A1.7 1.7 0 1 0 5.4 9 A1.7 1.7 0 1 0 5.4 5.6 Z M10.6 5.6 A1.7 1.7 0 1 0 10.6 9 A1.7 1.7 0 1 0 10.6 5.6 Z",
        )],
    ),
    glyph(
        AbilityIcon::Hexproof,
        &[pierced(
            "M8 0.8 L14.2 4.4 V11.6 L8 15.2 L1.8 11.6 V4.4 Z M8 3.2 L3.9 5.6 V10.4 L8 12.8 L12.1 10.4 V5.6 Z M8 5.2 L10.4 6.6 V9.4 L8 10.8 L5.6 9.4 V6.6 Z",
        )],
    ),
    glyph(
        AbilityIcon::Ward,
        &[pierced(
            "M8 0.8 L14 3.4 V8.4 C14 11.9 11.1 14.1 8 15.2 C4.9 14.1 2 11.9 2 8.4 V3.4 Z M8 3.4 L4.4 5 V8.2 C4.4 10.4 6.1 11.9 8 12.7 C9.9 11.9 11.6 10.4 11.6 8.2 V5 Z M8 5.4 L10.1 8 L8 10.6 L5.9 8 Z",
        )],
    ),
    glyph(
        AbilityIcon::Shroud,
        &[pierced(
            "M8 0.8 C4 1.8 3 6 1.8 15 H14.2 C13 6 12 1.8 8 0.8 Z M8 4 C10.2 5 10.7 7 10.2 9.6 H5.8 C5.3 7 5.8 5 8 4 Z",
        )],
    ),
    glyph(
        AbilityIcon::Indestructible,
        &[pierced(
            "M2 1.6 H14 V8 C14 11.6 10.9 13.9 8 15.2 C5.1 13.9 2 11.6 2 8 Z M8 4 L11 7.6 L8 11.6 L5 7.6 Z",
        )],
    ),
    glyph(
        AbilityIcon::Protection,
        &[pierced(
            "M8 1.2 A6.8 6.8 0 1 0 8 14.8 A6.8 6.8 0 1 0 8 1.2 Z M6.9 4.2 H9.1 V6.9 H11.8 V9.1 H9.1 V11.8 H6.9 V9.1 H4.2 V6.9 H6.9 Z",
        )],
    ),
    glyph(
        AbilityIcon::Defender,
        &[filled(
            "M2 1.6 H4.9 V3.8 H6.6 V1.6 H9.4 V3.8 H11.1 V1.6 H14 V6.6 H12.8 V14.6 H10 V11.4 A2 2 0 0 0 6 11.4 V14.6 H3.2 V6.6 H2 Z",
        )],
    ),
    glyph(
        AbilityIcon::CantAttack,
        &[
            filled(
                "M14.2 1.8 L13.6 4.4 L7 11 L5 9 L11.6 2.4 Z M3.4 8.6 L7.4 12.6 L6.2 13.8 L2.2 9.8 Z M3.5 11.7 L4.3 12.5 L2.7 14.1 L1.9 13.3 Z",
            ),
            stroked("M10.4 10.4 L14.4 14.4 M14.4 10.4 L10.4 14.4", 1.8),
        ],
    ),
    glyph(
        AbilityIcon::CantBlock,
        &[pierced(
            "M1.8 1.4 H14.2 V8 C14.2 11.7 11 14 8 15.4 C5 14 1.8 11.7 1.8 8 Z M5.5 4 L4.2 5.3 L6.7 7.8 L4.2 10.3 L5.5 11.6 L8 9.1 L10.5 11.6 L11.8 10.3 L9.3 7.8 L11.8 5.3 L10.5 4 L8 6.5 Z",
        )],
    ),
    glyph(
        AbilityIcon::Evasion,
        &[filled(
            "M1.4 14 C1.4 6 6 3.2 10.4 3.4 V0.8 L15 5 L10.4 9.2 V6.6 C7 6.5 4.6 8.6 4.6 14 Z M7.6 10.2 H13.4 V14.4 H7.6 Z",
        )],
    ),
    glyph(
        AbilityIcon::Phasing,
        &[stroked(
            "M9.6 2 A6.2 6.2 0 0 1 14 6.4 M14 9.6 A6.2 6.2 0 0 1 9.6 14 M6.4 14 A6.2 6.2 0 0 1 2 9.6 M2 6.4 A6.2 6.2 0 0 1 6.4 2",
            2.2,
        )],
    ),
    glyph(
        AbilityIcon::Other,
        &[filled(
            "M8 0.8 L10 6 L15.2 8 L10 10 L8 15.2 L6 10 L0.8 8 L6 6 Z",
        )],
    ),
    glyph(AbilityIcon::Lost, &[stroked("M1.5 14.5 L14.5 1.5", 2.4)]),
];
