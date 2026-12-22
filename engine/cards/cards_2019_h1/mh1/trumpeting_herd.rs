// Generated from the card store by `just card header`: notes go below the end marker.
//! Trumpeting Herd {2}{G}{G}
//! Sorcery
//!
//! Create a 3/3 green Elephant creature token.
//! Rebound (If you cast this spell from your hand, exile it as it resolves. At the beginning of
//! your next upkeep, you may cast this card from exile without paying its mana cost.)
// End of the generated card header.
// Phase draft 22b2d8b0bfd0: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
