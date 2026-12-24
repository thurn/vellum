// Generated from the card store by `just card header`: notes go below the end marker.
//! Lucid Dreams {3}{U}{U}
//! Sorcery
//!
//! Draw X cards, where X is the number of card types among cards in your graveyard.
// End of the generated card header.
// Phase draft 3f00c2ba3908: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LucidDreams
    .abilities(&[Ability::spell().where_x().effect(&Effect::Draw {
        player: you(),
        count: Amount::Distinct(Quality::CardType, &graveyard_of(&Players::You)),
    })])
    .card();
