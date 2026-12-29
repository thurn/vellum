// Generated from the card store by `just card header`: notes go below the end marker.
//! Lavaleaper {3}{R}
//! Creature — Elemental, 4/4
//!
//! All creatures have haste.
//! Whenever a player taps a basic land for mana, that player adds one mana of any type that land
//! produced.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Lavaleaper
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::Types(Types::CREATURE)),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::HASTE)],
        }),
        Ability::mana_change(&ManaChange::adds(
            Tapped::A(Filter::All(&[
                Filter::Supertypes(Supertypes::BASIC),
                land(),
            ])),
            Added::TypeProduced,
        )),
    ])
    .wordings(&[Wording::of(1).refers(&[(0, Reference::That(ReferenceNoun::Land))])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
