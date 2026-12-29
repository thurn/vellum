// Generated from the card store by `just card header`: notes go below the end marker.
//! Chelonian Tackle {2}{G}
//! Sorcery
//!
//! Target creature you control gets +0/+10 until end of turn. Then it fights up to one target
//! creature an opponent controls. (Each deals damage equal to its power to the other.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChelonianTackle
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::permanent(Filter::All(&[creature(), yours()])),
            TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::All(&[creature(), Filter::Whose(&Players::EachOpponent)]),
            ),
        ])
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(0, 10)],
                Duration::EndOfTurn,
            ),
            fight(target(), nth_target(1)),
        ]))])
    .card();
