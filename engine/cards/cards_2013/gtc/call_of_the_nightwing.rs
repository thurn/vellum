// Generated from the card store by `just card header`: notes go below the end marker.
//! Call of the Nightwing {2}{U}{B}
//! Sorcery
//!
//! Create a 1/1 blue and black Horror creature token with flying.
//! Cipher (Then you may exile this spell card encoded on a creature you control. Whenever that
//! creature deals combat damage to a player, its controller may cast a copy of the encoded card
//! without paying its mana cost.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Call of the Nightwing
static HORROR: CardDef = Token::HorrorToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::CallOfTheNightwing
    .abilities(&[Ability::spell().effect(&sequence(&[create_tokens(you(), &HORROR, 1), cipher()]))])
    .card()
    .creating(&[&HORROR]);
