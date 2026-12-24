// Generated from the card store by `just card header`: notes go below the end marker.
//! Unwavering Initiate {2}{W}
//! Creature — Human Warrior, 3/2
//!
//! Vigilance
//! Embalm {4}{W} ({4}{W}, Exile this card from your graveyard: Create a token that's a copy of it,
//! except it's a white Zombie Human Warrior with no mana cost. Embalm only as a sorcery.)
// End of the generated card header.
// Provisional (unread eaa8d563e0e5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UnwaveringInitiate
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::embalm(mana("{4}{W}"), 0)])
    .excepts(&[EMBALMED])
    .card();
