// Generated from the card store by `just card header`: notes go below the end marker.
//! Verdant Force {5}{G}{G}{G}
//! Creature — Elemental, 7/7
//!
//! At the beginning of each upkeep, create a 1/1 green Saproling creature token.
// End of the generated card header.
// Provisional (unread 3b233856fa52, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Verdant Force
static SAPROLING: CardDef = Token::SaprolingToken.card();

pub static CARD: CardDef = Printed::VerdantForce
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer))
            .effect(&create_tokens(you(), &SAPROLING, 1)),
    ])
    .card()
    .creating(&[&SAPROLING]);
