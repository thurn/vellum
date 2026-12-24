// Generated from the card store by `just card header`: notes go below the end marker.
//! Allied Reinforcements {3}{W}
//! Sorcery
//!
//! Create two 2/2 white Knight Ally creature tokens.
// End of the generated card header.
// Provisional (unread eba01c9cc64e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Allied Reinforcements
static KNIGHT_ALLY: CardDef = Token::KnightAllyToken.card();

pub static CARD: CardDef = Printed::AlliedReinforcements
    .abilities(&[Ability::spell().effect(&create_tokens(you(), &KNIGHT_ALLY, 2))])
    .card()
    .creating(&[&KNIGHT_ALLY]);
