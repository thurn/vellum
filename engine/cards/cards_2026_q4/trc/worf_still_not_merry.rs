// Generated from the card store by `just card header`: notes go below the end marker.
//! Worf, Still Not Merry {3}{R}{W}
//! Legendary Creature — Klingon Warrior Officer, 5/5
//!
//! Whenever Worf attacks, for each attacking non-Faerie creature, create a tapped and attacking 1/1
//! blue Faerie creature token with flying.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Worf, Still Not Merry
static FAERIE: CardDef = Token::FaerieToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::WorfStillNotMerry
    .abilities(&[whenever_attacks(&create_tokens_arriving(
        you(),
        &FAERIE,
        Amount::Count(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Not(&Filter::Subtype(Subtype::Faerie)),
            Filter::Attacking,
        ]))),
        Arrival::attacking(each_opponent()),
    ))])
    .card()
    .creating(&[&FAERIE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
