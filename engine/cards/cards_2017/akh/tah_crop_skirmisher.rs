// Generated from the card store by `just card header`: notes go below the end marker.
//! Tah-Crop Skirmisher {1}{U}
//! Creature — Snake Warrior, 2/1
//!
//! Embalm {3}{U} ({3}{U}, Exile this card from your graveyard: Create a token that's a copy of it,
//! except it's a white Zombie Snake Warrior with no mana cost. Embalm only as a sorcery.)
// End of the generated card header.
// Provisional (unread 46e80b87297b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TahCropSkirmisher
    .abilities(&[Ability::embalm(mana("{3}{U}"), 0)])
    .excepts(&[EMBALMED])
    .card();
