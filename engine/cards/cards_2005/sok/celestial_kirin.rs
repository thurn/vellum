// Generated from the card store by `just card header`: notes go below the end marker.
//! Celestial Kirin {2}{W}{W}
//! Legendary Creature — Kirin Spirit, 3/3
//!
//! Flying
//! Whenever you cast a Spirit or Arcane spell, destroy all permanents with that spell's mana value.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CelestialKirin
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::casts(
        Players::You,
        Filter::AnyOf(&[
            Filter::Subtype(Subtype::Spirit),
            Filter::Subtype(Subtype::Arcane),
        ]),
    ))
    .effect(&destroy(permanents(Filter::stat(
        Stat::ManaValue,
        Comparison::Equal,
        StatValue::Amount(&Amount::ManaValue(Objects::TriggeredOn)),
    ))))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Spell))])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
