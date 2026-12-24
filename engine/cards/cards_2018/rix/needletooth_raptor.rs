// Generated from the card store by `just card header`: notes go below the end marker.
//! Needletooth Raptor {3}{R}
//! Creature — Dinosaur, 2/2
//!
//! Enrage — Whenever this creature is dealt damage, it deals 5 damage to target creature an
//! opponent controls.
// End of the generated card header.
// Provisional (unread edeef261408d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NeedletoothRaptor
    .abilities(&[Ability::triggered(&Trigger::IS_DEALT_DAMAGE)
        .enrage()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ]),
        ))
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Fixed(5),
        })])
    .card();
