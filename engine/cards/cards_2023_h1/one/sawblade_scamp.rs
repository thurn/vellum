// Generated from the card store by `just card header`: notes go below the end marker.
//! Sawblade Scamp {R}
//! Creature — Phyrexian Beast, 1/1
//!
//! Haste
//! Whenever you cast a noncreature spell, put an oil counter on this creature.
//! {T}, Remove an oil counter from this creature: It deals 1 damage to each opponent.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SawbladeScamp
    .keywords(Keywords::HASTE)
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, noncreature())).effect(&add_counters(
            this(),
            CounterKind::Oil,
            1,
        )),
        Ability::activated(Cost::of_parts(&[
            CostPart::TAP,
            CostPart::remove(CounterKind::Oil),
        ]))
        .effect(&Effect::DealDamage {
            to: Recipients::Players(each_opponent()),
            amount: Amount::Fixed(1),
        }),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();
