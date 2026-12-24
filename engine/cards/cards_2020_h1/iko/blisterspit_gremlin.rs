// Generated from the card store by `just card header`: notes go below the end marker.
//! Blisterspit Gremlin {R}
//! Creature — Gremlin, 1/1
//!
//! {1}, {T}: This creature deals 1 damage to each opponent.
//! Whenever you cast a noncreature spell, untap this creature.
// End of the generated card header.
// Provisional (unread 57c9826cf3dd, rulings, ui): `just set debt` says what is left to settle.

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
