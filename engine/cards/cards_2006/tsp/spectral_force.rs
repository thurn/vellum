// Generated from the card store by `just card header`: notes go below the end marker.
//! Spectral Force {3}{G}{G}
//! Creature — Elemental Spirit, 8/8
//!
//! Trample
//! Whenever this creature attacks, if defending player controls no black permanents, it doesn't
//! untap during your next untap step.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpectralForce
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .only_if(&Condition::Compare(
            Amount::Count(&permanents_controlled_by(
                &Players::DefendingPlayer,
                Filter::Colors(Colors::BLACK),
            )),
            Comparison::Equal,
            Amount::Fixed(0),
        ))
        .effect(&Effect::Keyword(&KeywordEffect::NextTime(
            NextTime::SkipUntapOf {
                objects: this(),
                player: you(),
            },
        )))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
