// Generated from the card store by `just card header`: notes go below the end marker.
//! Mischievous Mystic {1}{U}
//! Creature — Human Wizard, 2/1
//!
//! Flying
//! Whenever you draw your second card each turn, create a 1/1 blue Faerie creature token with
//! flying.
// End of the generated card header.
// Provisional (unread 9e35aa212475, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Mischievous Mystic
static FAERIE: CardDef = Token::FaerieToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef =
    Printed::MischievousMystic
        .keywords(Keywords::FLYING)
        .abilities(&[
            Ability::triggered(&const { Trigger::draws_nth(Players::You, 2) })
                .effect(&create_tokens(you(), &FAERIE, 1)),
        ])
        .card()
        .creating(&[&FAERIE]);
