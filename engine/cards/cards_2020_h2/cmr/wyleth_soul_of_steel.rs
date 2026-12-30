// Generated from the card store by `just card header`: notes go below the end marker.
//! Wyleth, Soul of Steel {1}{R}{W}
//! Legendary Creature — Human Warrior, 2/2
//!
//! Trample
//! Whenever Wyleth attacks, draw a card for each Aura and Equipment attached to it.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WylethSoulOfSteel
    .keywords(Keywords::TRAMPLE)
    .abilities(&[whenever_attacks(&Effect::Draw {
        player: you(),
        count: Amount::Count(&permanents(Filter::All(&[
            Filter::AnyOf(&[
                Filter::Subtype(Subtype::Aura),
                Filter::Subtype(Subtype::Equipment),
            ]),
            Filter::AttachedTo(&Objects::This),
        ]))),
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
