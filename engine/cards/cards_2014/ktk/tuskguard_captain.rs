// Generated from the card store by `just card header`: notes go below the end marker.
//! Tuskguard Captain {2}{G}
//! Creature — Human Warrior, 2/3
//!
//! Outlast {G} ({G}, {T}: Put a +1/+1 counter on this creature. Outlast only as a sorcery.)
//! Each creature you control with a +1/+1 counter on it has trample.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TuskguardCaptain
    .abilities(&[
        Ability::activated(Cost::of(mana("{G}"), &[CostPart::TAP]))
            .effect(&add_counters(this(), CounterKind::PlusOne, 1))
            .as_a_sorcery(),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                with_counter(CounterKind::PlusOne),
            ])),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::TRAMPLE)],
        }),
    ])
    .wordings(&[Wording::of(1).refers(&[(0, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
