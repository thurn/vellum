// Generated from the card store by `just card header`: notes go below the end marker.
//! Tremor {R}
//! Sorcery
//!
//! Tremor deals 1 damage to each creature without flying.
// End of the generated card header.
// Phase draft cc287f5a92c2: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Tremor
    .abilities(&[Ability::spell().effect(&Effect::DealDamage {
        to: Recipients::Permanents(permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Not(&Filter::Keywords(Keywords::FLYING)),
        ]))),
        amount: Amount::Fixed(1),
    })])
    .card();
