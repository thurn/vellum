// Generated from the card store by `just card header`: notes go below the end marker.
//! Reckless Blaze {3}{R}{R}
//! Sorcery — Lesson
//!
//! Reckless Blaze deals 5 damage to each creature. Whenever a creature you control dealt damage
//! this way dies this turn, add {R}.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

/// The ability carries the spell, so "dealt damage this way" is damage that this spell dealt.
const DIES: Trigger = Trigger::of(
    TriggerEvent::Dies,
    Subject::A(Filter::All(&[
        creature_you_control(),
        Filter::DEALT_DAMAGE_BY_CARRIED,
    ])),
);

pub static CARD: CardDef = Printed::RecklessBlaze
    .abilities(&[
        Ability::spell().effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Permanents(permanents(creature())),
                amount: Amount::Fixed(5),
            },
            delay_with(1, this()),
        ])),
        Ability::triggered(&DIES.until(Duration::EndOfTurn)).effect(&add_mana_of_kind(
            you(),
            ManaColor::Red,
            Amount::Fixed(1),
        )),
    ])
    .card();
