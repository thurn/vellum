// Generated from the card store by `just card header`: notes go below the end marker.
//! Desolation Twin {10}
//! Creature — Eldrazi, 10/10
//!
//! When you cast this spell, create a 10/10 colorless Eldrazi creature token.
// End of the generated card header.
// Provisional (unread cda611f3b7bb, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Desolation Twin
static ELDRAZI: CardDef = Token::EldraziToken.card();

pub static CARD: CardDef = Printed::DesolationTwin
    .abilities(&[Ability::triggered(&Trigger::CAST)
        .on_the_stack()
        .effect(&create_tokens(you(), &ELDRAZI, 1))])
    .card()
    .creating(&[&ELDRAZI]);
