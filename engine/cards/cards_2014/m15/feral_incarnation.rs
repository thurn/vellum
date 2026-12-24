// Generated from the card store by `just card header`: notes go below the end marker.
//! Feral Incarnation {8}{G}
//! Sorcery
//!
//! Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell
//! pays for {1} or one mana of that creature's color.)
//! Create three 3/3 green Beast creature tokens.
// End of the generated card header.
// Provisional (unread b401033f7bc9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Feral Incarnation
static BEAST: CardDef = Token::BeastTokenG.card();

pub static CARD: CardDef = Printed::FeralIncarnation
    .keywords(Keywords::CONVOKE)
    .abilities(&[Ability::spell().effect(&create_tokens(you(), &BEAST, 3))])
    .card()
    .creating(&[&BEAST]);
