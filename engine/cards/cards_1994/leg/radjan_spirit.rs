// Generated from the card store by `just card header`: notes go below the end marker.
//! Radjan Spirit {3}{G}
//! Creature — Spirit, 3/2
//!
//! {T}: Target creature loses flying until end of turn.
// End of the generated card header.
// Phase draft 5b126df0580a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RadjanSpirit
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::LoseKeywords(Keywords::FLYING)],
            Duration::EndOfTurn,
        ))])
    .card();
