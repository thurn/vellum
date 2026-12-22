// Generated from the card store by `just card header`: notes go below the end marker.
//! Ryusei, the Falling Star {5}{R}
//! Legendary Creature — Dragon Spirit, 5/5
//!
//! Flying
//! When Ryusei dies, it deals 5 damage to each creature without flying.
// End of the generated card header.
// Phase draft 6d0a64b1cae8: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RyuseiTheFallingStar
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::DIES).effect(&Effect::DealDamage {
            to: Recipients::Permanents(permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Keywords(Keywords::FLYING)),
            ]))),
            amount: Amount::Fixed(5),
        }),
    ])
    .card();
