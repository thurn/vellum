// Generated from the card store by `just card header`: notes go below the end marker.
//! Pest Summoning {1}{B/G}{B/G}
//! Sorcery — Lesson
//!
//! Create two 1/1 black and green Pest creature tokens with "When this token dies, you gain 1
//! life."
// End of the generated card header.
// Provisional (unread d4d7217fd308, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Pest Summoning
static PEST: CardDef = Token::PestToken
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&gain_life(you(), 1))])
    .card();

pub static CARD: CardDef = Printed::PestSummoning
    .abilities(&[Ability::spell().effect(&create_tokens(you(), &PEST, 2))])
    .card()
    .creating(&[&PEST]);
