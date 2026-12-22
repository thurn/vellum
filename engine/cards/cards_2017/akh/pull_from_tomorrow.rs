// Generated from the card store by `just card header`: notes go below the end marker.
//! Pull from Tomorrow {X}{U}{U}
//! Instant
//!
//! Draw X cards, then discard a card.
// End of the generated card header.
// Phase draft fd21214009dc: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PullFromTomorrow
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::Draw {
            player: you(),
            count: Amount::X,
        },
        discard(you(), 1),
    ]))])
    .card();
