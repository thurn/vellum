// Generated from the card store by `just card header`: notes go below the end marker.
//! Exhibition Magician {2}{R}
//! Creature — Human Wizard, 2/1
//!
//! When this creature enters, choose one —
//! • Create a 1/1 green and white Citizen creature token.
//! • Create a Treasure token. (It's an artifact with "{T}, Sacrifice this token: Add one mana of
//! any color.")
// End of the generated card header.
// Provisional (unread c02f20f3fbd4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Exhibition Magician
use crate::tokens::TREASURE;
static CITIZEN: CardDef = Token::CitizenToken.card();

pub static CARD: CardDef = Printed::ExhibitionMagician
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS).choosing(&Modal::choose_one(&[
            Mode::new(&create_tokens(you(), &CITIZEN, 1), &[]),
            Mode::new(&create_tokens(you(), &TREASURE, 1), &[]),
        ])),
    ])
    .card()
    .creating(&[&CITIZEN, &TREASURE]);
