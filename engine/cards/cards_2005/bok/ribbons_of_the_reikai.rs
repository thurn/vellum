// Generated from the card store by `just card header`: notes go below the end marker.
//! Ribbons of the Reikai {4}{U}
//! Sorcery — Arcane
//!
//! Draw a card for each Spirit you control.
// End of the generated card header.
// Phase draft 5bc8b0c3cfdc: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RibbonsOfTheReikai
    .abilities(&[Ability::spell().effect(&Effect::Draw {
        player: you(),
        count: Amount::Count(&permanents(Filter::All(&[
            Filter::Subtype(Subtype::Spirit),
            Filter::Whose(&Players::You),
        ]))),
    })])
    .card();
