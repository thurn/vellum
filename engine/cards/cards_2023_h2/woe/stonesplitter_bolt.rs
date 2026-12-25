// Generated from the card store by `just card header`: notes go below the end marker.
//! Stonesplitter Bolt {X}{R}
//! Instant
//!
//! Bargain (You may sacrifice an artifact, enchantment, or token as you cast this spell.)
//! Stonesplitter Bolt deals X damage to target creature or planeswalker. If this spell was
//! bargained, it deals twice X damage to that permanent instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const TWICE_X: Amount = Amount::Times(2, &Amount::X);

pub static CARD: CardDef = Printed::StonesplitterBolt
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::PLANESWALKER),
            ]),
        ))
        .effect(&if_else(
            Condition::Paid(CastingKind::Bargain),
            &Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: TWICE_X,
            },
            &Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::X,
            },
        ))])
    .casting(&[CastingOption::Bargain])
    .card();
