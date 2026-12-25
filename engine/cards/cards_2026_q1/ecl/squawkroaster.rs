// Generated from the card store by `just card header`: notes go below the end marker.
//! Squawkroaster {3}{R}
//! Creature — Elemental, */4
//!
//! Double strike
//! Vivid — Squawkroaster's power is equal to the number of colors among permanents you control.
// End of the generated card header.
// Provisional (unread 0b1ab8f34bea, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Squawkroaster
    .keywords(Keywords::DOUBLE_STRIKE)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[power_is(&Amount::Distinct(
            Quality::Color,
            &permanents(Filter::Whose(&Players::You)),
        ))],
    })])
    .flavor_words(&[FlavorWord::new(0, "Vivid")])
    .card();
