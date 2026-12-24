// Generated from the card store by `just card header`: notes go below the end marker.
//! Assert Perfection {1}{G}
//! Sorcery
//!
//! Target creature you control gets +1/+0 until end of turn. It deals damage equal to its power to
//! up to one target creature an opponent controls.
// End of the generated card header.
// Provisional (unread 9ad4ca5baf10, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AssertPerfection
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ),
            TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
                ]),
            ),
        ])
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(1, 0)],
                Duration::EndOfTurn,
            ),
            damage_from(
                nth_target(0),
                &Recipients::Permanents(nth_target(1)),
                Amount::Power(nth_target(0)),
            ),
        ]))])
    .card();
