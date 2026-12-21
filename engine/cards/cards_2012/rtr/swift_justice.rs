// Generated from the card store by `just card header`: notes go below the end marker.
//! Swift Justice {W}
//! Instant
//!
//! Until end of turn, target creature gets +1/+0 and gains first strike and lifelink.
// End of the generated card header.
// Phase draft 1c16ff240170: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SwiftJustice
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[
                Modification::ModifyPt(1, 0),
                Modification::AddKeywords(Keywords::FIRST_STRIKE.union(Keywords::LIFELINK)),
            ],
            Duration::EndOfTurn,
        ))])
    .card();
