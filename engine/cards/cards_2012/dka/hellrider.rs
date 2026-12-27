// Generated from the card store by `just card header`: notes go below the end marker.
//! Hellrider {2}{R}{R}
//! Creature — Devil, 3/3
//!
//! Haste
//! Whenever a creature you control attacks, this creature deals 1 damage to the player or
//! planeswalker it's attacking.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

const YOURS_ATTACKS: Trigger = Trigger::of(
    TriggerEvent::Attacks,
    Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::Hellrider
    .keywords(Keywords::HASTE)
    .abilities(&[
        Ability::triggered(&YOURS_ATTACKS).effect(&Effect::DealDamage {
            to: Recipients::AttackedBy(Objects::TriggeredOn),
            amount: Amount::Fixed(1),
        }),
    ])
    .card();
