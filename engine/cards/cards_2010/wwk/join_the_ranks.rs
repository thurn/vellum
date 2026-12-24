// Generated from the card store by `just card header`: notes go below the end marker.
//! Join the Ranks {3}{W}
//! Instant
//!
//! Create two 1/1 white Soldier Ally creature tokens.
// End of the generated card header.
// Provisional (unread 9acba78d52fc, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Join the Ranks
static SOLDIER_ALLY: CardDef = Token::SoldierAllyToken.card();

pub static CARD: CardDef = Printed::JoinTheRanks
    .abilities(&[Ability::spell().effect(&create_tokens(you(), &SOLDIER_ALLY, 2))])
    .card()
    .creating(&[&SOLDIER_ALLY]);
