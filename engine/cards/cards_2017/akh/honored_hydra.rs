// Generated from the card store by `just card header`: notes go below the end marker.
//! Honored Hydra {5}{G}
//! Creature — Snake Hydra, 6/6
//!
//! Trample
//! Embalm {3}{G} ({3}{G}, Exile this card from your graveyard: Create a token that's a copy of it,
//! except it's a white Zombie Snake Hydra with no mana cost. Embalm only as a sorcery.)
// End of the generated card header.
// Provisional (unread 2bdd7ce8d07a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HonoredHydra
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::embalm(mana("{3}{G}"), 0)])
    .excepts(&[EMBALMED])
    .card();
