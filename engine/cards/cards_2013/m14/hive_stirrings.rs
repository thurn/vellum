// Generated from the card store by `just card header`: notes go below the end marker.
//! Hive Stirrings {2}{W}
//! Sorcery
//!
//! Create two 1/1 colorless Sliver creature tokens.
// End of the generated card header.
// Provisional (unread 948d267106a3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Hive Stirrings
static SLIVER: CardDef = Token::SliverToken.card();

pub static CARD: CardDef = Printed::HiveStirrings
    .abilities(&[Ability::spell().effect(&create_tokens(you(), &SLIVER, 2))])
    .card()
    .creating(&[&SLIVER]);
