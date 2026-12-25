// Generated from the card store by `just card header`: notes go below the end marker.
//! Envoy of the Ancestors {2}{W}
//! Creature — Human Cleric, 2/3
//!
//! Outlast {W} ({W}, {T}: Put a +1/+1 counter on this creature. Outlast only as a sorcery.)
//! Modified creatures you control have lifelink. (Equipment, Auras you control, and counters are
//! modifications.)
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EnvoyOfTheAncestors
    .abilities(&[
        Ability::activated(Cost::of(mana("{W}"), &[CostPart::TAP]))
            .effect(&add_counters(this(), CounterKind::PlusOne, 1))
            .as_a_sorcery(),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Modified,
            ])),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::LIFELINK)],
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ENVOY: &str = Card::EnvoyOfTheAncestors;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Envoy of the Ancestors with a counter gives itself lifelink")
                .permanents(
                    P0,
                    &[Permanent::new(ENVOY).counters(CounterKind::PlusOne, 1)],
                )
                .actions(&[
                    ME.attacks_with(ENVOY),
                    advance_to(1, TurnStep::EndOfCombat),
                    THEM.life(17),
                    ME.life(23),
                ]),
        ];
}
