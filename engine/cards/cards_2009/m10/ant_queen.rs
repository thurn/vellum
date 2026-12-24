// Generated from the card store by `just card header`: notes go below the end marker.
//! Ant Queen {3}{G}{G}
//! Creature — Insect, 5/5
//!
//! {1}{G}: Create a 1/1 green Insect creature token.
// End of the generated card header.
// Provisional (unread 028d2f25b4e7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Ant Queen
static INSECT: CardDef = Token::InsectToken.card();

pub static CARD: CardDef = Printed::AntQueen
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}{G}"))).effect(&create_tokens(you(), &INSECT, 1)),
    ])
    .card()
    .creating(&[&INSECT]);
