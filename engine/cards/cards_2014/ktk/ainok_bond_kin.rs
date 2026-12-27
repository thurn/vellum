// Generated from the card store by `just card header`: notes go below the end marker.
//! Ainok Bond-Kin {1}{W}
//! Creature — Dog Soldier, 2/1
//!
//! Outlast {1}{W} ({1}{W}, {T}: Put a +1/+1 counter on this creature. Outlast only as a sorcery.)
//! Each creature you control with a +1/+1 counter on it has first strike.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AinokBondKin
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}{W}"), &[CostPart::TAP]))
            .effect(&add_counters(this(), CounterKind::PlusOne, 1))
            .as_a_sorcery(),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                with_counter(CounterKind::PlusOne),
            ])),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
        }),
    ])
    .wordings(&[Wording::of(1).refers(&[(0, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
