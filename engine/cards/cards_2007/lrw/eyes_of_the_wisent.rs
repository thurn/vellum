// Generated from the card store by `just card header`: notes go below the end marker.
//! Eyes of the Wisent {1}{G}
//! Kindred Enchantment — Elemental
//!
//! Whenever an opponent casts a blue spell during your turn, you may create a 4/4 green Elemental
//! creature token.
// End of the generated card header.
// Provisional (unread bbef52ece46a, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Eyes of the Wisent
static ELEMENTAL: CardDef = Token::ElementalTokenG.card();

pub static CARD: CardDef = Printed::EyesOfTheWisent
    .abilities(&[Ability::triggered(&Trigger::casts(
        Players::EachOpponent,
        Filter::Colors(Colors::BLUE),
    ))
    .triggers_while(&Condition::TurnOf(Players::You))
    .effect(&may(you(), &create_tokens(you(), &ELEMENTAL, 1)))])
    .card()
    .creating(&[&ELEMENTAL]);
