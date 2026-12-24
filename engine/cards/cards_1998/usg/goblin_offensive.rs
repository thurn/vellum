// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Offensive {X}{1}{R}{R}
//! Sorcery
//!
//! Create X 1/1 red Goblin creature tokens.
// End of the generated card header.
// Provisional (unread e39ecfa7d359, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Goblin Offensive
static GOBLIN: CardDef = Token::GoblinToken.card();

pub static CARD: CardDef = Printed::GoblinOffensive
    .abilities(&[Ability::spell().effect(&create_tokens_arriving(
        you(),
        &GOBLIN,
        Amount::X,
        Arrival::NONE,
    ))])
    .card()
    .creating(&[&GOBLIN]);
