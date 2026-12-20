// Generated from the card store by `just card header`: notes go below the end marker.
//! Midnight Haunting {2}{W}
//! Instant
//!
//! Create two 1/1 white Spirit creature tokens with flying.
// End of the generated card header.
// Phase draft bf633b7de0f3: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Midnight Haunting
static SPIRIT: CardDef = Token::SpiritToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::MidnightHaunting
    .abilities(&[Ability::spell().effect(&create_tokens(you(), &SPIRIT, 2))])
    .card()
    .creating(&[&SPIRIT]);
