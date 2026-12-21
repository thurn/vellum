// Generated from the card store by `just card header`: notes go below the end marker.
//! Saltfield Recluse {2}{W}
//! Creature — Human Rebel Cleric, 1/2
//!
//! {T}: Target creature gets -2/-0 until end of turn.
// End of the generated card header.
// Phase draft bcf942614964: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SaltfieldRecluse
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(-2, 0)],
            Duration::EndOfTurn,
        ))])
    .card();
