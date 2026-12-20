// Generated from the card store by `just card header`: notes go below the end marker.
//! Phytoburst {1}{G}
//! Sorcery
//!
//! Target creature gets +5/+5 until end of turn.
// End of the generated card header.
// Phase draft 73f6a3d8f751: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Phytoburst
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(5, 5)],
            Duration::EndOfTurn,
        ))])
    .card();
