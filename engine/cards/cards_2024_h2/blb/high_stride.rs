// Generated from the card store by `just card header`: notes go below the end marker.
//! High Stride {G}
//! Instant
//!
//! Target creature gets +1/+3 and gains reach until end of turn. Untap it.
// End of the generated card header.
// Phase draft ea99a120c688: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HighStride
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[
                    Modification::ModifyPt(1, 3),
                    Modification::AddKeywords(Keywords::REACH),
                ],
                Duration::EndOfTurn,
            ),
            Effect::Untap(target()),
        ]))])
    .card();
