// Generated from the card store by `just card header`: notes go below the end marker.
//! Samut's Sprint {R}
//! Instant
//!
//! Target creature gets +2/+1 and gains haste until end of turn. Scry 1.
// End of the generated card header.
// Phase draft 2b56aa7cc9eb: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SamutsSprint
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[
                    Modification::ModifyPt(2, 1),
                    Modification::AddKeywords(Keywords::HASTE),
                ],
                Duration::EndOfTurn,
            ),
            scry(you(), 1),
        ]))])
    .card();
