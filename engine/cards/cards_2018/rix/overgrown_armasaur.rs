// Generated from the card store by `just card header`: notes go below the end marker.
//! Overgrown Armasaur {3}{G}{G}
//! Creature — Dinosaur, 4/4
//!
//! Enrage — Whenever this creature is dealt damage, create a 1/1 green Saproling creature token.
// End of the generated card header.
// Provisional (unread 683fd3fa7b3f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Overgrown Armasaur
static SAPROLING: CardDef = Token::SaprolingToken.card();

pub static CARD: CardDef = Printed::OvergrownArmasaur
    .abilities(&[Ability::triggered(&Trigger::IS_DEALT_DAMAGE)
        .enrage()
        .effect(&create_tokens(you(), &SAPROLING, 1))])
    .card()
    .creating(&[&SAPROLING]);
