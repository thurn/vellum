// Generated from the card store by `just card header`: notes go below the end marker.
//! Wyluli Wolf {1}{G}
//! Creature — Wolf, 1/1
//!
//! {T}: Target creature gets +1/+1 until end of turn.
// End of the generated card header.
// Phase draft d99b28dd344b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WyluliWolf
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        ))])
    .card();
