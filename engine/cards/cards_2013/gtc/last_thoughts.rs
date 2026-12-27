// Generated from the card store by `just card header`: notes go below the end marker.
//! Last Thoughts {3}{U}
//! Sorcery
//!
//! Draw a card.
//! Cipher (Then you may exile this spell card encoded on a creature you control. Whenever that
//! creature deals combat damage to a player, its controller may cast a copy of the encoded card
//! without paying its mana cost.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LastThoughts
    .abilities(&[Ability::spell().effect(&sequence(&[draw(you(), 1), cipher()]))])
    .card();
