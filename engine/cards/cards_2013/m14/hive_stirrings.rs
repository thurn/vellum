// Generated from the card store by `just card header`: notes go below the end marker.
//! Hive Stirrings {2}{W}
//! Sorcery
//!
//! Create two 1/1 colorless Sliver creature tokens.
// End of the generated card header.
// Phase draft 948d267106a3: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Hive Stirrings
static SLIVER: CardDef = Token::SliverToken.card();

pub static CARD: CardDef = Printed::HiveStirrings
    .abilities(&[Ability::spell().effect(&create_tokens(you(), &SLIVER, 2))])
    .card()
    .creating(&[&SLIVER]);
