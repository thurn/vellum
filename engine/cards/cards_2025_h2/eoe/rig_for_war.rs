// Generated from the card store by `just card header`: notes go below the end marker.
//! Rig for War {1}{R}
//! Instant
//!
//! Target creature gets +3/+0 and gains reach and first strike until end of turn.
// End of the generated card header.
// Provisional (sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RigForWar
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[
                Modification::ModifyPt(3, 0),
                Modification::AddKeywords(Keywords::REACH.union(Keywords::FIRST_STRIKE)),
            ],
            Duration::EndOfTurn,
        ))])
    .card();
