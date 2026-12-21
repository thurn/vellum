// Generated from the card store by `just card header`: notes go below the end marker.
//! Whipflare {1}{R}
//! Sorcery
//!
//! Whipflare deals 2 damage to each nonartifact creature.
// End of the generated card header.
// Phase draft 765266990cae: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Whipflare
    .abilities(&[Ability::spell().effect(&Effect::DealDamage {
        to: Recipients::Permanents(permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Not(&Filter::Types(Types::ARTIFACT)),
        ]))),
        amount: Amount::Fixed(2),
    })])
    .card();
