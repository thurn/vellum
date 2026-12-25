// Generated from the card store by `just card header`: notes go below the end marker.
//! Vampiric Dragon {6}{B}{R}
//! Creature — Vampire Dragon, 5/5
//!
//! Flying
//! Whenever a creature dealt damage by this creature this turn dies, put a +1/+1 counter on this
//! creature.
//! {1}{R}: This creature deals 1 damage to target creature.
// End of the generated card header.
// Provisional (unread f076212a7818, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::DealtDamageByThisThisTurn,
    ])),
);

pub static CARD: CardDef = Printed::VampiricDragon
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&add_counters(this(), CounterKind::PlusOne, 1)),
        Ability::activated(Cost::mana(mana("{1}{R}")))
            .target(&TargetSpec::creature())
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(1),
            }),
    ])
    .card();
