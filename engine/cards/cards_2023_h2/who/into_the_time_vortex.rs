// Generated from the card store by `just card header`: notes go below the end marker.
//! Into the Time Vortex {4}{R}
//! Sorcery
//!
//! Cascade (When you cast this spell, exile cards from the top of your library until you exile a
//! nonland card that costs less. You may cast it without paying its mana cost. Put the exiled cards
//! on the bottom in a random order.)
//! Rebound (If you cast this spell from your hand, exile it as it resolves. At the beginning of
//! your next upkeep, you may cast this card from exile without paying its mana cost.)
// End of the generated card header.
// Phase draft 6906f77e3713: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IntoTheTimeVortex
    .abilities(&[Ability::cascade(), Ability::rebound()])
    .card();
