// Generated from the card store by `just card header`: notes go below the end marker.
//! Voracious Bibliophile {3}{U}
//! Creature — Dragon, 3/3
//!
//! Flying, vigilance
//! Whenever you cast a spell with one or more targets, draw that many cards.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VoraciousBibliophile
    .keywords(Keywords::FLYING.union(Keywords::VIGILANCE))
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, Filter::Any))
            .only_if(&Condition::Compare(
                Amount::TriggeringTargets,
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&Effect::Draw {
                player: you(),
                count: Amount::TriggeringTargets,
            }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
