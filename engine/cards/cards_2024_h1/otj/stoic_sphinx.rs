// Generated from the card store by `just card header`: notes go below the end marker.
//! Stoic Sphinx {2}{U}{U}
//! Creature — Sphinx, 5/3
//!
//! Flash
//! Flying
//! This creature has hexproof as long as you haven't cast a spell this turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StoicSphinx
    .keywords(Keywords::FLASH.union(Keywords::FLYING))
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Tally(Players::You, Tally::SpellsCast, Span::ThisTurn),
            Comparison::Equal,
            Amount::Fixed(0),
        )),
        modifications: &[Modification::AddKeywords(Keywords::HEXPROOF)],
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
