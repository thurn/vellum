// Generated from the card store by `just card header`: notes go below the end marker.
//! Flow of Ideas {5}{U}
//! Sorcery
//!
//! Draw a card for each Island you control.
// End of the generated card header.
// Provisional (unread 4abf66b024ad, rulings, ui): `just set debt` says what is left to settle.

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
