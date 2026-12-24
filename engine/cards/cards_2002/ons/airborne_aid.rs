// Generated from the card store by `just card header`: notes go below the end marker.
//! Airborne Aid {3}{U}
//! Sorcery
//!
//! Draw a card for each Bird on the battlefield.
// End of the generated card header.
// Provisional (unread b9e7d335c2b0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AirborneAid
    .abilities(&[Ability::spell().effect(&Effect::Draw {
        player: you(),
        count: Amount::Count(&permanents(Filter::Subtype(Subtype::Bird))),
    })])
    .card();
