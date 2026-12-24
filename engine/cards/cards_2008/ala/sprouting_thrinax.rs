// Generated from the card store by `just card header`: notes go below the end marker.
//! Sprouting Thrinax {B}{R}{G}
//! Creature — Lizard, 3/3
//!
//! When this creature dies, create three 1/1 green Saproling creature tokens.
// End of the generated card header.
// Provisional (unread 6b6924684cf2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Sprouting Thrinax
static SAPROLING: CardDef = Token::SaprolingToken.card();

pub static CARD: CardDef = Printed::SproutingThrinax
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&create_tokens(you(), &SAPROLING, 3))])
    .card()
    .creating(&[&SAPROLING]);
