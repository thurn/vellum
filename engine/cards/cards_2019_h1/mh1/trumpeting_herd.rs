// Generated from the card store by `just card header`: notes go below the end marker.
//! Trumpeting Herd {2}{G}{G}
//! Sorcery
//!
//! Create a 3/3 green Elephant creature token.
//! Rebound (If you cast this spell from your hand, exile it as it resolves. At the beginning of
//! your next upkeep, you may cast this card from exile without paying its mana cost.)
// End of the generated card header.
// Provisional (unread 22b2d8b0bfd0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Trumpeting Herd
static ELEPHANT: CardDef = Token::ElephantToken.card();

pub static CARD: CardDef = Printed::TrumpetingHerd
    .abilities(&[
        Ability::spell().effect(&create_tokens(you(), &ELEPHANT, 1)),
        Ability::rebound(),
    ])
    .card()
    .creating(&[&ELEPHANT]);
