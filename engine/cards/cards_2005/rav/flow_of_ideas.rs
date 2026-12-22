// Generated from the card store by `just card header`: notes go below the end marker.
//! Flow of Ideas {5}{U}
//! Sorcery
//!
//! Draw a card for each Island you control.
// End of the generated card header.
// Phase draft 4abf66b024ad: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FlowOfIdeas
    .abilities(&[Ability::spell().effect(&Effect::Draw {
        player: you(),
        count: Amount::Count(&permanents(Filter::All(&[
            Filter::Subtype(Subtype::Island),
            Filter::Whose(&Players::You),
        ]))),
    })])
    .card();
