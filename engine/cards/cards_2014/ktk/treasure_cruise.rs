// Generated from the card store by `just card header`: notes go below the end marker.
//! Treasure Cruise {7}{U}
//! Sorcery
//!
//! Delve (Each card you exile from your graveyard while casting this spell pays for {1}.)
//! Draw three cards.
// End of the generated card header.
// Phase draft a89446380fb0: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TreasureCruise
    .keywords(Keywords::DELVE)
    .abilities(&[Ability::spell().effect(&draw(you(), 3))])
    .card();
