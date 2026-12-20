// Generated from the card store by `just card header`: notes go below the end marker.
//! Fists of the Anvil {1}{R}
//! Instant
//!
//! Target creature gets +4/+0 until end of turn.
// End of the generated card header.
// Phase draft a61f1df7c00c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FistsOfTheAnvil
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(4, 0)],
            Duration::EndOfTurn,
        ))])
    .card();
