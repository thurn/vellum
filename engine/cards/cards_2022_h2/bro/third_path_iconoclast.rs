// Generated from the card store by `just card header`: notes go below the end marker.
//! Third Path Iconoclast {U}{R}
//! Creature — Human Monk, 2/1
//!
//! Whenever you cast a noncreature spell, create a 1/1 colorless Soldier artifact creature token.
// End of the generated card header.
// Provisional (unread 0fb3281d99e4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Third Path Iconoclast
static SOLDIER: CardDef = Token::SoldierTokenC.card();

pub static CARD: CardDef =
    Printed::ThirdPathIconoclast
        .abilities(&[
            Ability::triggered(&Trigger::casts(Players::You, noncreature()))
                .effect(&create_tokens(you(), &SOLDIER, 1)),
        ])
        .card()
        .creating(&[&SOLDIER]);
