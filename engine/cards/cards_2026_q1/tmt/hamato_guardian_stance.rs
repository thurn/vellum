// Generated from the card store by `just card header`: notes go below the end marker.
//! Hamato Guardian Stance {W}
//! Instant
//!
//! Target creature gets +1/+3 and gains flying until end of turn. Scry 1. (Look at the top card of
//! your library. You may put that card on the bottom.)
// End of the generated card header.
// Phase draft 2dd00f0bfb7b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HamatoGuardianStance
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[
                    Modification::ModifyPt(1, 3),
                    Modification::AddKeywords(Keywords::FLYING),
                ],
                Duration::EndOfTurn,
            ),
            scry(you(), 1),
        ]))])
    .card();
