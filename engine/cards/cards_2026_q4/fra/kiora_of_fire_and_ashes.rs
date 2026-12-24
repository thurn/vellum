// Generated from the card store by `just card header`: notes go below the end marker.
//! Kiora of Fire and Ashes {4}{R}{R}
//! Legendary Creature — Merfolk Noble, 2/2
//!
//! When Kiora enters, create a 5/5 red Dragon creature token with flying.
//! {8}: Create a 5/5 red Dragon creature token with flying.
// End of the generated card header.
// Provisional (unread 642a1bf8a873, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Kiora of Fire and Ashes
static DRAGON: CardDef = Token::DragonToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::KioraOfFireAndAshes
    .abilities(&[
        when_enters(&create_tokens(you(), &DRAGON, 1)),
        Ability::activated(Cost::mana(mana("{8}"))).effect(&create_tokens(you(), &DRAGON, 1)),
    ])
    .card()
    .creating(&[&DRAGON]);
