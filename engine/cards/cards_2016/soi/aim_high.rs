// Generated from the card store by `just card header`: notes go below the end marker.
//! Aim High {1}{G}
//! Instant
//!
//! Untap target creature. It gets +2/+2 and gains reach until end of turn.
// End of the generated card header.
// Phase draft c0f87639ca4a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AimHigh
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            Effect::Untap(target()),
            modify(
                target(),
                &[
                    Modification::ModifyPt(2, 2),
                    Modification::AddKeywords(Keywords::REACH),
                ],
                Duration::EndOfTurn,
            ),
        ]))])
    .card();
