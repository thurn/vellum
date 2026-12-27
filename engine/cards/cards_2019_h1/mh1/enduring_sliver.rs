// Generated from the card store by `just card header`: notes go below the end marker.
//! Enduring Sliver {1}{W}
//! Creature — Sliver, 2/2
//!
//! Outlast {2} ({2}, {T}: Put a +1/+1 counter on this creature. Outlast only as a sorcery.)
//! Other Sliver creatures you control have outlast {2}.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static OUTLAST: Ability = Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP]))
    .effect(&add_counters(this(), CounterKind::PlusOne, 1))
    .as_a_sorcery();

pub static CARD: CardDef = Printed::EnduringSliver
    .abilities(&[
        OUTLAST,
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                creature_you_control(),
                Filter::Subtype(Subtype::Sliver),
            ]))),
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
    ])
    .grants(&[OUTLAST])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ENDURING: &str = Card::EnduringSliver;
    const METALLIC: &str = Card::MetallicSliver;
    const AUTOMATON: &str = Card::UniversalAutomaton;
    const TREASON: &str = Card::ActOfTreason;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Enduring Sliver gives your other Slivers outlast, changelings among them")
            .interaction(&[METALLIC])
            .battlefield(
                P0,
                &[
                    ENDURING,
                    METALLIC,
                    AUTOMATON,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                ],
            )
            .actions(&[
                ME.activates(ENDURING, 0),
                Resolve,
                ME.counters(ENDURING, CounterKind::PlusOne, 1),
                ME.activates_granted(METALLIC, 0),
                Resolve,
                ME.activates_granted(AUTOMATON, 0),
                Resolve,
                ME.counters(METALLIC, CounterKind::PlusOne, 1),
                ME.counters(AUTOMATON, CounterKind::PlusOne, 1),
                ME.tapped(METALLIC, 1),
                ME.tapped(AUTOMATON, 1),
            ]),
        // Identical abilities are offered once, so the grant from each shows on a third Sliver.
        Scenario::new("Two Enduring Slivers give another Sliver outlast")
            .interaction(&[METALLIC])
            .battlefield(
                P0,
                &[ENDURING, ENDURING, METALLIC, Card::Plains, Card::Plains],
            )
            .actions(&[
                ME.activates_granted(METALLIC, 0),
                Resolve,
                ME.counters(METALLIC, CounterKind::PlusOne, 1),
                ME.tapped(ENDURING, 0),
            ]),
        Scenario::new("A Sliver taken from the opponent gains Enduring Sliver's outlast")
            .interaction(&[TREASON, METALLIC])
            .hand(P0, &[TREASON])
            .battlefield(
                P0,
                &[
                    ENDURING,
                    Card::Mountain,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                ],
            )
            .battlefield(P1, &[METALLIC])
            .actions(&[
                ME.casts(TREASON),
                ME.targets(METALLIC),
                Resolve,
                ME.activates_granted(METALLIC, 0),
                Resolve,
                ME.counters(METALLIC, CounterKind::PlusOne, 1),
            ]),
    ];
}
