// Generated from the card store by `just card header`: notes go below the end marker.
//! Incandescent Aria {R}{G}{W}
//! Sorcery
//!
//! Incandescent Aria deals 3 damage to each nontoken creature.
// End of the generated card header.
// Phase draft ff3e4d0aad15: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IncandescentAria
    .abilities(&[Ability::spell().effect(&Effect::DealDamage {
        to: Recipients::Permanents(permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Not(&Filter::Token),
        ]))),
        amount: Amount::Fixed(3),
    })])
    .card();
