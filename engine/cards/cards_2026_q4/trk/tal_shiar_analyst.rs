// Generated from the card store by `just card header`: notes go below the end marker.
//! Tal Shiar Analyst {2}{R}
//! Creature — Romulan Scientist, 3/2
//!
//! {T}: This creature deals 1 damage to each opponent.
//! Whenever you cast a noncreature spell, untap this creature.
// End of the generated card header.
// Phase draft 5d84e9fb1c29: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TalShiarAnalyst
    .abilities(&[
        Ability::activated(Cost::TAP).effect(&Effect::DealDamage {
            to: Recipients::Players(each_opponent()),
            amount: Amount::Fixed(1),
        }),
        Ability::triggered(&Trigger::casts(Players::You, noncreature()))
            .effect(&Effect::Untap(this())),
    ])
    .card();
