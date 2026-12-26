// Generated from the card store by `just card header`: notes go below the end marker.
//! Liliana's Standard Bearer {2}{B}
//! Creature — Zombie Knight, 3/1
//!
//! Flash
//! When this creature enters, draw X cards, where X is the number of creatures that died under your
//! control this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LilianasStandardBearer
    .keywords(Keywords::FLASH)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .where_x()
        .effect(&Effect::Draw {
            player: you(),
            count: Amount::Tally(Players::You, Tally::CreaturesDied, Span::ThisTurn),
        })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
