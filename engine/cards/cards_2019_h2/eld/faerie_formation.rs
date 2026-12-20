// Generated from the card store by `just card header`: notes go below the end marker.
//! Faerie Formation {4}{U}
//! Creature — Faerie, 5/4
//!
//! Flying
//! {3}{U}: Create a 1/1 blue Faerie creature token with flying. Draw a card.
// End of the generated card header.
// Phase draft 69c77d502b94: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Faerie Formation
static FAERIE: CardDef = Token::FaerieToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::FaerieFormation
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{3}{U}"))).effect(&sequence(&[
            create_tokens(you(), &FAERIE, 1),
            draw(you(), 1),
        ])),
    ])
    .card()
    .creating(&[&FAERIE]);
