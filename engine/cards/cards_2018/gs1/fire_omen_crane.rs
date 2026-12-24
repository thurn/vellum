// Generated from the card store by `just card header`: notes go below the end marker.
//! Fire-Omen Crane {3}{R}{R}
//! Creature — Bird Spirit, 3/3
//!
//! Flying (This creature can't be blocked except by creatures with flying or reach.)
//! Whenever this creature attacks, it deals 1 damage to target creature an opponent controls.
// End of the generated card header.
// Provisional (unread c7aeb4b0f2da, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FireOmenCrane
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ]),
        ))
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Fixed(1),
        })])
    .card();
