// Generated from the card store by `just card header`: notes go below the end marker.
//! Flame-Kin War Scout {3}{R}
//! Creature — Elemental Scout, 2/4
//!
//! When another creature enters, sacrifice this creature. If you do, this creature deals 4 damage
//! to that creature.
// End of the generated card header.
// Provisional (unread 5b5e963e0bdc, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FlameKinWarScout
    .abilities(&[Ability::triggered(
        &const {
            Trigger::of(
                vellum_card::TriggerEvent::Enters,
                vellum_card::Subject::Another(Filter::Types(Types::CREATURE)),
            )
        },
    )
    .effect(&sequence(&[
        sacrifice(this()),
        if_then(
            Condition::Did,
            &Effect::DealDamage {
                to: Recipients::Permanents(that_card()),
                amount: Amount::Fixed(4),
            },
        ),
    ]))])
    .card();
