// Generated from the card store by `just card header`: notes go below the end marker.
//! Morgue Toad {2}{B}
//! Creature — Frog, 2/2
//!
//! Sacrifice this creature: Add {U}{R}.
// End of the generated card header.
// Provisional (unread f4b00503bda3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MorgueToad
    .abilities(&[Ability::mana_of(
        Cost::of_parts(&[CostPart::SACRIFICE]),
        &[Term::one(ManaColor::Blue), Term::one(ManaColor::Red)],
    )])
    .card();
