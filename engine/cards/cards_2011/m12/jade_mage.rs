// Generated from the card store by `just card header`: notes go below the end marker.
//! Jade Mage {1}{G}
//! Creature — Human Shaman, 2/1
//!
//! {2}{G}: Create a 1/1 green Saproling creature token.
// End of the generated card header.
// Provisional (unread d7989226b594, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Jade Mage
static SAPROLING: CardDef = Token::SaprolingToken.card();

pub static CARD: CardDef = Printed::JadeMage
    .abilities(&[
        Ability::activated(Cost::mana(mana("{2}{G}"))).effect(&create_tokens(you(), &SAPROLING, 1)),
    ])
    .card()
    .creating(&[&SAPROLING]);
