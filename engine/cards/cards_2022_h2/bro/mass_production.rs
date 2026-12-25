// Generated from the card store by `just card header`: notes go below the end marker.
//! Mass Production {5}{W}
//! Sorcery
//!
//! Create four 1/1 colorless Soldier artifact creature tokens.
// End of the generated card header.
// Provisional (unread a545a8a5d6ef, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Mass Production
static SOLDIER: CardDef = Token::SoldierTokenC.card();

pub static CARD: CardDef = Printed::MassProduction
    .abilities(&[Ability::spell().effect(&create_tokens(you(), &SOLDIER, 4))])
    .card()
    .creating(&[&SOLDIER]);
