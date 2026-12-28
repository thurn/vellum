// Generated from the card store by `just card header`: notes go below the end marker.
//! Backslide {1}{U}
//! Instant
//!
//! Turn target creature with a morph ability face down.
//! Cycling {U} ({U}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Backslide
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::permanent(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::HasMorph,
            ])))
            .effect(&turn_face_down(target())),
        Ability::cycling(mana("{U}")),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
