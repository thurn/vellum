// Generated from the card store by `just card header`: notes go below the end marker.
//! Daily Bugle Newspaper {2}
//! Artifact
//!
//! {2}, {T}: Draw a card, then discard a card. Create a Treasure token. (It's an artifact with
//! "{T}, Sacrifice this token: Add one mana of any color.")
// End of the generated card header.
// Phase draft 01eb464e493d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::DailyBugleNewspaper
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP])).effect(&sequence(&[
            draw(you(), 1),
            discard(you(), 1),
            create_tokens(you(), &TREASURE, 1),
        ])),
    ])
    .card()
    .creating(&[&TREASURE]);
