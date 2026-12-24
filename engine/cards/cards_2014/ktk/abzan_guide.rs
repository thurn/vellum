// Generated from the card store by `just card header`: notes go below the end marker.
//! Abzan Guide {3}{W}{B}{G}
//! Creature — Human Warrior, 4/4
//!
//! Lifelink (Damage dealt by this creature also causes you to gain that much life.)
//! Morph {2}{W}{B}{G} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up
//! any time for its morph cost.)
// End of the generated card header.
// Provisional (unread cdf6b9ba8653, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AbzanGuide
    .keywords(Keywords::LIFELINK)
    .casting(&[CastingOption::Morph(Cost::mana(mana("{2}{W}{B}{G}")))])
    .card();
