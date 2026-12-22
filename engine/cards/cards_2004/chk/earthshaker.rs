// Generated from the card store by `just card header`: notes go below the end marker.
//! Earthshaker {4}{R}{R}
//! Creature — Spirit, 4/5
//!
//! Whenever you cast a Spirit or Arcane spell, this creature deals 2 damage to each creature
//! without flying.
// End of the generated card header.
// Phase draft 47c0848a849c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Earthshaker
    .abilities(&[Ability::triggered(&Trigger::casts(
        Players::You,
        Filter::AnyOf(&[
            Filter::Subtype(Subtype::Spirit),
            Filter::Subtype(Subtype::Arcane),
        ]),
    ))
    .effect(&Effect::DealDamage {
        to: Recipients::Permanents(permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Not(&Filter::Keywords(Keywords::FLYING)),
        ]))),
        amount: Amount::Fixed(2),
    })])
    .card();
