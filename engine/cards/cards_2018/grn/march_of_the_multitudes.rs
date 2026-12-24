// Generated from the card store by `just card header`: notes go below the end marker.
//! March of the Multitudes {X}{G}{W}{W}
//! Instant
//!
//! Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell
//! pays for {1} or one mana of that creature's color.)
//! Create X 1/1 white Soldier creature tokens with lifelink.
// End of the generated card header.
// Provisional (unread 3e4a29ff4af8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: March of the Multitudes
static SOLDIER: CardDef = Token::SoldierToken.keywords(Keywords::LIFELINK).card();

pub static CARD: CardDef = Printed::MarchOfTheMultitudes
    .keywords(Keywords::CONVOKE)
    .abilities(&[Ability::spell().effect(&create_tokens_arriving(
        you(),
        &SOLDIER,
        Amount::X,
        Arrival::NONE,
    ))])
    .card()
    .creating(&[&SOLDIER]);
