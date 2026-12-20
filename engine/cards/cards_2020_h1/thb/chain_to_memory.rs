// Generated from the card store by `just card header`: notes go below the end marker.
//! Chain to Memory {U}
//! Instant
//!
//! Target creature gets -4/-0 until end of turn. Scry 2.
// End of the generated card header.
// Phase draft ae5c7271026b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChainToMemory
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(-4, 0)],
                Duration::EndOfTurn,
            ),
            scry(you(), 2),
        ]))])
    .card();
