// Generated from the card store by `just card header`: notes go below the end marker.
//! Screaming Fury {2}{R}
//! Sorcery
//!
//! Target creature gets +5/+0 and gains haste until end of turn.
// End of the generated card header.
// Phase draft a334ddc3684e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScreamingFury
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[
                Modification::ModifyPt(5, 0),
                Modification::AddKeywords(Keywords::HASTE),
            ],
            Duration::EndOfTurn,
        ))])
    .card();
