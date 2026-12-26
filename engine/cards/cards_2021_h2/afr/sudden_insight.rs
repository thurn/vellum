// Generated from the card store by `just card header`: notes go below the end marker.
//! Sudden Insight {4}{U}{U}
//! Instant
//!
//! Draw a card for each different mana value among nonland cards in your graveyard.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static NONLAND: Objects = cards_in(Zone::Graveyard, &Players::You, nonland());

pub static CARD: CardDef = Printed::SuddenInsight
    .abilities(&[Ability::spell().effect(&Effect::Draw {
        player: you(),
        count: Amount::Distinct(Quality::ManaValue, &NONLAND),
    })])
    .card();
