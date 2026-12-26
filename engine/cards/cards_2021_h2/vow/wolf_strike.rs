// Generated from the card store by `just card header`: notes go below the end marker.
//! Wolf Strike {2}{G}
//! Instant
//!
//! Target creature you control gets +2/+0 until end of turn if it's night. Then it deals damage
//! equal to its power to target creature you don't control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WolfStrike
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[creature(), Filter::Whose(&Players::You)]),
            ),
            TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[creature(), Filter::Not(&Filter::Whose(&Players::You))]),
            ),
        ])
        .effect(&sequence(&[
            if_then(
                Condition::ItIs(TimeOfDay::Night),
                &modify(
                    target(),
                    &[Modification::ModifyPt(2, 0)],
                    Duration::EndOfTurn,
                ),
            ),
            damage_from(
                target(),
                &Recipients::Permanents(nth_target(1)),
                Amount::Power(target()),
            ),
        ]))])
    .card();
