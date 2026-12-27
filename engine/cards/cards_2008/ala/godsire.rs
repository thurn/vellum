// Generated from the card store by `just card header`: notes go below the end marker.
//! Godsire {4}{R}{G}{G}{W}
//! Creature — Beast, 8/8
//!
//! Vigilance
//! {T}: Create an 8/8 Beast creature token that's red, green, and white.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Godsire
static BEAST: CardDef = Token::BeastTokenWrg.card();

pub static CARD: CardDef = Printed::Godsire
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::activated(Cost::TAP).effect(&create_tokens(you(), &BEAST, 1))])
    .card()
    .creating(&[&BEAST]);
