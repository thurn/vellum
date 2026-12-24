// Generated from the card store by `just card header`: notes go below the end marker.
//! Centaur Glade {3}{G}{G}
//! Enchantment
//!
//! {2}{G}{G}: Create a 3/3 green Centaur creature token.
// End of the generated card header.
// Provisional (unread 73f5414cd599, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Centaur Glade
static CENTAUR: CardDef = Token::CentaurToken.card();

pub static CARD: CardDef = Printed::CentaurGlade
    .abilities(&[
        Ability::activated(Cost::mana(mana("{2}{G}{G}"))).effect(&create_tokens(
            you(),
            &CENTAUR,
            1,
        )),
    ])
    .card()
    .creating(&[&CENTAUR]);
