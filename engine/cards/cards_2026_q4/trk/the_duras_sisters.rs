// Generated from the card store by `just card header`: notes go below the end marker.
//! The Duras Sisters {B/R}{B/R}
//! Legendary Creature — Klingon Warrior, 3/2
//!
//! When The Duras Sisters die, create a 2/1 red Klingon Warrior creature token with haste.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: The Duras Sisters
static KLINGON_WARRIOR: CardDef = Token::KlingonWarriorToken.keywords(Keywords::HASTE).card();

pub static CARD: CardDef = Printed::TheDurasSisters
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&create_tokens(
        you(),
        &KLINGON_WARRIOR,
        1,
    ))])
    .card()
    .creating(&[&KLINGON_WARRIOR]);
