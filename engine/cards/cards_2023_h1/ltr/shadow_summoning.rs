// Generated from the card store by `just card header`: notes go below the end marker.
//! Shadow Summoning {W}{B}
//! Sorcery
//!
//! Create two tapped 1/1 white Spirit creature tokens with flying.
// End of the generated card header.
// Phase draft a02fef242963: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Shadow Summoning
static SPIRIT: CardDef = Token::SpiritTokenW.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::ShadowSummoning
    .abilities(&[Ability::spell().effect(&create_tapped_tokens(you(), &SPIRIT, 2))])
    .card()
    .creating(&[&SPIRIT]);
