// Generated from the card store by `just card header`: notes go below the end marker.
//! Flickering Spirit {3}{W}
//! Creature — Spirit, 2/2
//!
//! Flying
//! {3}{W}: Exile this creature, then return it to the battlefield under its owner's control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FlickeringSpirit
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{3}{W}"))).effect(&sequence(&[
            exile(this()),
            put_onto_battlefield(&onto_battlefield_under(those(), owner_of(those()))),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
