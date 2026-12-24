// Generated from the card store by `just card header`: notes go below the end marker.
//! Imperial Oath {5}{W}
//! Sorcery
//!
//! Create three 2/2 white Samurai creature tokens with vigilance. Scry 3.
// End of the generated card header.
// Provisional (unread a159dd6bc9e5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Imperial Oath
static SAMURAI: CardDef = Token::SamuraiToken.keywords(Keywords::VIGILANCE).card();

pub static CARD: CardDef = Printed::ImperialOath
    .abilities(&[Ability::spell().effect(&sequence(&[
        create_tokens(you(), &SAMURAI, 3),
        scry(you(), 3),
    ]))])
    .card()
    .creating(&[&SAMURAI]);
