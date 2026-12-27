// Generated from the card store by `just card header`: notes go below the end marker.
//! Trostani's Summoner {5}{G}{W}
//! Creature — Elf Shaman, 1/1
//!
//! When this creature enters, create a 2/2 white Knight creature token with vigilance, a 3/3 green
//! Centaur creature token, and a 4/4 green Rhino creature token with trample.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Trostani's Summoner
static KNIGHT: CardDef = Token::KnightToken.keywords(Keywords::VIGILANCE).card();
static CENTAUR: CardDef = Token::CentaurToken.card();
static RHINO: CardDef = Token::RhinoToken.keywords(Keywords::TRAMPLE).card();

pub static CARD: CardDef = Printed::TrostanisSummoner
    .abilities(&[when_enters(&sequence(&[
        create_tokens(you(), &KNIGHT, 1),
        create_tokens(you(), &CENTAUR, 1),
        create_tokens(you(), &RHINO, 1),
    ]))])
    .card()
    .creating(&[&KNIGHT, &CENTAUR, &RHINO]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
