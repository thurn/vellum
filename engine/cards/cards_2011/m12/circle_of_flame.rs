// Generated from the card store by `just card header`: notes go below the end marker.
//! Circle of Flame {1}{R}
//! Enchantment
//!
//! Whenever a creature without flying attacks you or a planeswalker you control, this enchantment
//! deals 1 damage to that creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Attacks,
    vellum_card::Subject::A(Filter::All(&[
        creature(),
        Filter::Not(&Filter::Keywords(Keywords::FLYING)),
        Filter::AttackingYouOrYourPlaneswalkers,
    ])),
);

pub static CARD: CardDef = Printed::CircleOfFlame
    .abilities(
        &[Ability::triggered(&TRIGGER_0).effect(&Effect::DealDamage {
            to: Recipients::Permanents(that_card()),
            amount: Amount::Fixed(1),
        })],
    )
    .card();
