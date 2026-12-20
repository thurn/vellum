// Generated from the card store by `just card header`: notes go below the end marker.
//! Ghosts of the Damned {1}{B}{B}
//! Creature — Spirit, 0/2
//!
//! {T}: Target creature gets -1/-0 until end of turn.
// End of the generated card header.
// Phase draft e0fae78d81cb: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GhostsOfTheDamned
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(-1, 0)],
            Duration::EndOfTurn,
        ))])
    .card();
