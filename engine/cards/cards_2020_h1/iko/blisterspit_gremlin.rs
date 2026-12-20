// Generated from the card store by `just card header`: notes go below the end marker.
//! Blisterspit Gremlin {R}
//! Creature — Gremlin, 1/1
//!
//! {1}, {T}: This creature deals 1 damage to each opponent.
//! Whenever you cast a noncreature spell, untap this creature.
// End of the generated card header.
// Phase draft 57c9826cf3dd: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlisterspitGremlin
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP])).effect(&Effect::DealDamage {
            to: Recipients::Players(each_opponent()),
            amount: Amount::Fixed(1),
        }),
        Ability::triggered(&Trigger::casts(Players::You, noncreature()))
            .effect(&Effect::Untap(this())),
    ])
    .card();
