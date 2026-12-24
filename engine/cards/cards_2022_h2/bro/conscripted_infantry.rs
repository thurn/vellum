// Generated from the card store by `just card header`: notes go below the end marker.
//! Conscripted Infantry {2}{R}
//! Creature — Human Soldier, 3/1
//!
//! When this creature dies, create a 1/1 colorless Soldier artifact creature token.
// End of the generated card header.
// Provisional (unread fac0d60c8ba8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Conscripted Infantry
static SOLDIER: CardDef = Token::SoldierTokenC.card();

pub static CARD: CardDef = Printed::ConscriptedInfantry
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&create_tokens(you(), &SOLDIER, 1))])
    .card()
    .creating(&[&SOLDIER]);
