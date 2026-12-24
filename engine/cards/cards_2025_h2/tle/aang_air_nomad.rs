// Generated from the card store by `just card header`: notes go below the end marker.
//! Aang, Air Nomad {3}{W}{W}
//! Legendary Creature — Human Avatar Ally, 5/4
//!
//! Flying (This creature can't be blocked except by creatures with flying or reach.)
//! Vigilance (Attacking doesn't cause this creature to tap.)
//! Other creatures you control have vigilance.
// End of the generated card header.
// Provisional (unread bf193465fba0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AangAirNomad
    .keywords(Keywords::FLYING.union(Keywords::VIGILANCE))
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::Other(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ]))),
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::VIGILANCE)],
    })])
    .card();
