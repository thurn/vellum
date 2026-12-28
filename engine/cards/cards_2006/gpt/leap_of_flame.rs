// Generated from the card store by `just card header`: notes go below the end marker.
//! Leap of Flame {U}{R}
//! Instant
//!
//! Replicate {U}{R} (When you cast this spell, copy it for each time you paid its replicate cost.
//! You may choose new targets for the copies.)
//! Target creature gets +1/+0 and gains flying and first strike until end of turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LeapOfFlame
    .casting(&[CastingOption::Replicate {
        cost: mana("{U}{R}"),
        parts: &[],
    }])
    .abilities(&[
        Ability::replicate(),
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[
                    Modification::ModifyPt(1, 0),
                    Modification::AddKeywords(Keywords::FLYING.union(Keywords::FIRST_STRIKE)),
                ],
                Duration::EndOfTurn,
            )),
    ])
    .card();
