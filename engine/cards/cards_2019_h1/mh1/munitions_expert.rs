// Generated from the card store by `just card header`: notes go below the end marker.
//! Munitions Expert {B}{R}
//! Creature — Goblin, 1/1
//!
//! Flash
//! When this creature enters, you may have it deal damage to target creature or planeswalker equal
//! to the number of Goblins you control.
// End of the generated card header.
// Provisional (unread 927011f0cc13, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MunitionsExpert
    .keywords(Keywords::FLASH)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .recipient_first()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::PLANESWALKER),
            ]),
        ))
        .effect(&may(
            you(),
            &Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Goblin),
                    Filter::Whose(&Players::You),
                ]))),
            },
        ))])
    .card();
