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
// Provisional (unread 0816d20bdf61, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArdentPlea
    .abilities(&[Ability::cascade(), Ability::exalted()])
    .card();
