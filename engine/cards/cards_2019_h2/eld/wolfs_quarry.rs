// Generated from the card store by `just card header`: notes go below the end marker.
//! Wolf's Quarry {4}{G}{G}
//! Sorcery
//!
//! Create three 1/1 green Boar creature tokens with "When this token dies, create a Food token." (A
//! Food token is an artifact with "{2}, {T}, Sacrifice this token: You gain 3 life.")
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::FOOD;

static BOAR: CardDef = Token::BoarToken
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&create_tokens(you(), &FOOD, 1))])
    .card()
    .creating(&[&FOOD]);

pub static CARD: CardDef = Printed::WolfsQuarry
    .abilities(&[Ability::spell().effect(&create_tokens(you(), &BOAR, 3))])
    .card()
    .creating(&[&BOAR]);
