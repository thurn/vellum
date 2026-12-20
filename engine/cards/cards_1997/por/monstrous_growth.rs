// Generated from the card store by `just card header`: notes go below the end marker.
//! Monstrous Growth {1}{G}
//! Sorcery
//!
//! Target creature gets +4/+4 until end of turn.
// End of the generated card header.
// Phase draft 2286c25a35f9: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MonstrousGrowth
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(4, 4)],
            Duration::EndOfTurn,
        ))])
    .card();
