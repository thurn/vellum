// Generated from the card store by `just card header`: notes go below the end marker.
//! Benalish Sleeper {1}{W}
//! Creature — Phyrexian Human Soldier, 3/1
//!
//! Kicker {B} (You may pay an additional {B} as you cast this spell.)
//! When this creature enters, if it was kicked, each player sacrifices a creature of their choice.
// End of the generated card header.
// Provisional (unread 5a75e4488b75, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BenalishSleeper
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::Paid(CastingKind::Kicker))
        .effect(&sacrifice_chosen(
            each_player(),
            Filter::Types(Types::CREATURE),
            1,
        ))])
    .casting(&[CastingOption::Kicker {
        cost: mana("{B}"),
        min_x: 0,
        parts: &[],
    }])
    .card();
