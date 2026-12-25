// Generated from the card store by `just card header`: notes go below the end marker.
//! Distract the Guards {1}{W}{W}
//! Sorcery
//!
//! Freerunning {1}{W} (You may cast this spell for its freerunning cost if you dealt combat damage
//! to a player this turn with an Assassin or commander.)
//! Create three 1/1 white Human Rogue creature tokens.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Distract the Guards
static HUMAN_ROGUE: CardDef = Token::HumanRogueToken.card();

pub static CARD: CardDef = Printed::DistractTheGuards
    .abilities(&[Ability::spell().effect(&create_tokens(you(), &HUMAN_ROGUE, 3))])
    .casting(&[CastingOption::keyed(
        CostKeyword::Freerunning,
        mana("{1}{W}"),
    )])
    .card()
    .creating(&[&HUMAN_ROGUE]);
