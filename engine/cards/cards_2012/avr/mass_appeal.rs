// Generated from the card store by `just card header`: notes go below the end marker.
//! Mass Appeal {2}{U}
//! Sorcery
//!
//! Draw a card for each Human you control.
// End of the generated card header.
// Provisional (unread 0a46c961f3ae, rulings, ui): `just set debt` says what is left to settle.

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
