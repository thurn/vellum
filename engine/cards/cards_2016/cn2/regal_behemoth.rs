// Generated from the card store by `just card header`: notes go below the end marker.
//! Regal Behemoth {4}{G}{G}
//! Creature — Dinosaur, 5/5
//!
//! Trample
//! When this creature enters, you become the monarch.
//! Whenever you tap a land for mana while you're the monarch, add an additional one mana of any
//! color.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RegalBehemoth
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        when_enters(&become_monarch(you())),
        Ability::mana_change(&ManaChange::adds(
            Tapped::Your(Filter::Types(Types::LAND)),
            Added::AnyColor(1),
        ))
        .only_if(&Condition::Holds(Players::You, PlayerDesignation::Monarch)),
    ])
    .card()
    .creating(&[&crate::designations::THE_MONARCH]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
