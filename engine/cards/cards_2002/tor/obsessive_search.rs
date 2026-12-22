// Generated from the card store by `just card header`: notes go below the end marker.
//! Obsessive Search {U}
//! Instant
//!
//! Draw a card.
//! Madness {U} (If you discard this card, discard it into exile. When you do, cast it for its
//! madness cost or put it into your graveyard.)
// End of the generated card header.
// Phase draft 9f01aaa9571d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ObsessiveSearch
    .abilities(&[Ability::spell().effect(&draw(you(), 1)), Ability::madness()])
    .casting(&[CastingOption::Madness(mana("{U}"))])
    .card();
