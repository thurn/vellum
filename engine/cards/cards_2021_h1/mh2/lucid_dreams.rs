// Generated from the card store by `just card header`: notes go below the end marker.
//! Lucid Dreams {3}{U}{U}
//! Sorcery
//!
//! Draw X cards, where X is the number of card types among cards in your graveyard.
// End of the generated card header.
// Provisional (unread 3f00c2ba3908, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LucidDreams
    .abilities(&[Ability::spell().where_x().effect(&Effect::Draw {
        player: you(),
        count: Amount::Distinct(Quality::CardType, &graveyard_of(&Players::You)),
    })])
    .card();
