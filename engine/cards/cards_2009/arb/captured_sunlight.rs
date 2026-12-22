// Generated from the card store by `just card header`: notes go below the end marker.
//! Captured Sunlight {2}{G}{W}
//! Sorcery
//!
//! Cascade (When you cast this spell, exile cards from the top of your library until you exile a
//! nonland card that costs less. You may cast it without paying its mana cost. Put the exiled cards
//! on the bottom in a random order.)
//! You gain 4 life.
// End of the generated card header.
// Phase draft 048102fff299: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CapturedSunlight
    .abilities(&[
        Ability::cascade(),
        Ability::spell().effect(&gain_life(you(), 4)),
    ])
    .card();
