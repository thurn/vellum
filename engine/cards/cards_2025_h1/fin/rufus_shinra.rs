// Generated from the card store by `just card header`: notes go below the end marker.
//! Rufus Shinra {1}{W}{B}
//! Legendary Creature — Human Noble, 2/4
//!
//! Whenever Rufus Shinra attacks, if you don't control a creature named Darkstar, create Darkstar,
//! a legendary 2/2 white and black Dog creature token.
// End of the generated card header.
// Provisional (proof, oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static DARKSTAR: CardDef = Token::Darkstar.card();

const A_DARKSTAR: Objects = permanents(Filter::All(&[
    creature(),
    Filter::Named("Darkstar"),
    yours(),
]));

pub static CARD: CardDef = Printed::RufusShinra
    .abilities(&[whenever_attacks(&create_tokens(you(), &DARKSTAR, 1))
        .only_if(&Condition::Not(&exists(&A_DARKSTAR)))])
    .card()
    .creating(&[&DARKSTAR]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
