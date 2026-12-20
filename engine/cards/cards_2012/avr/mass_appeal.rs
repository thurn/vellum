// Generated from the card store by `just card header`: notes go below the end marker.
//! Mass Appeal {2}{U}
//! Sorcery
//!
//! Draw a card for each Human you control.
// End of the generated card header.
// Phase draft 0a46c961f3ae: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MassAppeal
    .abilities(&[Ability::spell().effect(&Effect::Draw {
        player: you(),
        count: Amount::Count(&permanents(Filter::All(&[
            Filter::Subtype(Subtype::Human),
            Filter::Whose(&Players::You),
        ]))),
    })])
    .card();
