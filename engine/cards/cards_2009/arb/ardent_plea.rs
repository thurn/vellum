// Generated from the card store by `just card header`: notes go below the end marker.
//! Ardent Plea {1}{W}{U}
//! Enchantment
//!
//! Exalted (Whenever a creature you control attacks alone, that creature gets +1/+1 until end of
//! turn.)
//! Cascade (When you cast this spell, exile cards from the top of your library until you exile a
//! nonland card that costs less. You may cast it without paying its mana cost. Put the exiled cards
//! on the bottom in a random order.)
// End of the generated card header.
// Phase draft 0816d20bdf61: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArdentPlea
    .abilities(&[Ability::cascade(), Ability::exalted()])
    .card();
