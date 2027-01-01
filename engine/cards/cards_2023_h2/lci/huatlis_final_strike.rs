// Generated from the card store by `just card header`: notes go below the end marker.
//! Huatli's Final Strike {2}{G}
//! Instant
//!
//! Target creature you control gets +1/+0 until end of turn. It deals damage equal to its power to
//! target creature an opponent controls.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HuatlisFinalStrike
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::permanent(creature_you_control()),
            TargetSpec::permanent(Filter::All(&[
                creature(),
                Filter::Whose(&Players::EachOpponent),
            ])),
        ])
        .effect(&sequence(&[
            modify(
                nth_target(0),
                &[Modification::ModifyPt(1, 0)],
                Duration::EndOfTurn,
            ),
            Effect::Damage(DamageInstruction::DealDamageFrom {
                from: nth_target(0),
                to: &Recipients::Permanents(nth_target(1)),
                amount: Amount::Power(nth_target(0)),
            }),
        ]))])
    .card();
