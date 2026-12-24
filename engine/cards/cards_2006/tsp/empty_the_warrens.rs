// Generated from the card store by `just card header`: notes go below the end marker.
//! Empty the Warrens {3}{R}
//! Sorcery
//!
//! Create two 1/1 red Goblin creature tokens.
//! Storm (When you cast this spell, copy it for each spell cast before it this turn.)
// End of the generated card header.
// Provisional (unread fc6f4176bb42, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Empty the Warrens
static GOBLIN: CardDef = Token::GoblinTokenR11.card();

pub static CARD: CardDef = Printed::EmptyTheWarrens
    .abilities(&[
        Ability::spell().effect(&create_tokens(you(), &GOBLIN, 2)),
        Ability::storm(),
    ])
    .card()
    .creating(&[&GOBLIN]);
