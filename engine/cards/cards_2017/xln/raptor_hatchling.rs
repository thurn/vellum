// Generated from the card store by `just card header`: notes go below the end marker.
//! Raptor Hatchling {1}{R}
//! Creature — Dinosaur, 1/1
//!
//! Enrage — Whenever this creature is dealt damage, create a 3/3 green Dinosaur creature token with
//! trample.
// End of the generated card header.
// Provisional (unread 9207434efe81, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Raptor Hatchling
static DINOSAUR: CardDef = Token::DinosaurToken.keywords(Keywords::TRAMPLE).card();

pub static CARD: CardDef = Printed::RaptorHatchling
    .abilities(&[Ability::triggered(&Trigger::IS_DEALT_DAMAGE)
        .enrage()
        .effect(&create_tokens(you(), &DINOSAUR, 1))])
    .card()
    .creating(&[&DINOSAUR]);
