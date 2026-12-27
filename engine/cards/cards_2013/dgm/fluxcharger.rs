// Generated from the card store by `just card header`: notes go below the end marker.
//! Fluxcharger {2}{U}{R}
//! Creature — Weird, 1/5
//!
//! Flying
//! Whenever you cast an instant or sorcery spell, you may switch this creature's power and
//! toughness until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Fluxcharger
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, instant_or_sorcery())).effect(&may(
            you(),
            &modify(this(), &[Modification::SwitchPt], Duration::EndOfTurn),
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
