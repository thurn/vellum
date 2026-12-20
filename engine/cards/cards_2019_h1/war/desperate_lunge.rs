// Generated from the card store by `just card header`: notes go below the end marker.
//! Desperate Lunge {1}{W}
//! Instant
//!
//! Target creature gets +2/+2 and gains flying until end of turn. You gain 2 life.
// End of the generated card header.
// Phase draft 3d7c973c9d67: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DesperateLunge
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[
                    Modification::ModifyPt(2, 2),
                    Modification::AddKeywords(Keywords::FLYING),
                ],
                Duration::EndOfTurn,
            ),
            gain_life(you(), 2),
        ]))])
    .card();
