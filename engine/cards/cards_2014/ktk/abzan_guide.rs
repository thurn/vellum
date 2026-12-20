// Generated from the card store by `just card header`: notes go below the end marker.
//! Abzan Guide {3}{W}{B}{G}
//! Creature — Human Warrior, 4/4
//!
//! Lifelink (Damage dealt by this creature also causes you to gain that much life.)
//! Morph {2}{W}{B}{G} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up
//! any time for its morph cost.)
// End of the generated card header.
// Phase draft cdf6b9ba8653: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AbzanGuide
    .keywords(Keywords::LIFELINK)
    .casting(&[CastingOption::Morph(Cost::mana(mana("{2}{W}{B}{G}")))])
    .card();
