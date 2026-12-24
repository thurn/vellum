// Generated from the card store by `just card header`: notes go below the end marker.
//! Ral's Reinforcements {1}{R}
//! Sorcery
//!
//! Create two 1/1 blue and red Elemental creature tokens.
// End of the generated card header.
// Provisional (unread 5495398fa648, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Ral's Reinforcements
static ELEMENTAL: CardDef = Token::ElementalTokenUr.card();

pub static CARD: CardDef = Printed::RalsReinforcements
    .abilities(&[Ability::spell().effect(&create_tokens(you(), &ELEMENTAL, 2))])
    .card()
    .creating(&[&ELEMENTAL]);
