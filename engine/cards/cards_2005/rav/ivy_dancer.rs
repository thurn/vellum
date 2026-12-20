// Generated from the card store by `just card header`: notes go below the end marker.
//! Ivy Dancer {2}{G}
//! Creature — Dryad Shaman, 1/2
//!
//! {T}: Target creature gains forestwalk until end of turn. (It can't be blocked as long as
//! defending player controls a Forest.)
// End of the generated card header.
// Phase draft 30ccb703d028: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IvyDancer
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::AddKeywords(Keywords::FORESTWALK)],
            Duration::EndOfTurn,
        ))])
    .card();
