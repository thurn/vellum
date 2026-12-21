// Generated from the card store by `just card header`: notes go below the end marker.
//! Storm Strike {R}
//! Instant
//!
//! Target creature gets +1/+0 and gains first strike until end of turn. Scry 1.
// End of the generated card header.
// Phase draft ac9b97353108: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StormStrike
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[
                    Modification::ModifyPt(1, 0),
                    Modification::AddKeywords(Keywords::FIRST_STRIKE),
                ],
                Duration::EndOfTurn,
            ),
            scry(you(), 1),
        ]))])
    .card();
