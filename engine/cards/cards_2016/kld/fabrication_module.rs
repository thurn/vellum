// Generated from the card store by `just card header`: notes go below the end marker.
//! Fabrication Module {3}
//! Artifact
//!
//! Whenever you get one or more {E} (energy counters), put a +1/+1 counter on target creature you
//! control.
//! {4}, {T}: You get {E}.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef =
    Printed::FabricationModule
        .abilities(&[
            Ability::triggered(&Trigger::gets_counters(Players::You, CounterKind::Energy))
                .target(&TargetSpec::permanent(creature_you_control()))
                .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
            Ability::activated(Cost::of(mana("{4}"), &[CostPart::TAP]))
                .effect(&add_player_counters(you(), CounterKind::Energy, 1)),
        ])
        .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const MODULE: &str = Card::FabricationModule;

    pub const SCENARIOS: &[Scenario] = &[
        // Tapping to pay gives nothing yet. The energy arrives as the ability resolves, and
        // only then does the Module trigger.
        Scenario::new("Fabrication Module triggers after its energy ability resolves")
            .battlefield(
                P0,
                &[
                    MODULE,
                    Prop::Vanilla,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .actions(&[
                ME.activates(MODULE, 1),
                ME.tapped(MODULE, 1),
                ME.player_counters(CounterKind::Energy, 0),
                ME.counters(Prop::Vanilla, CounterKind::PlusOne, 0),
                Resolve,
                ME.player_counters(CounterKind::Energy, 1),
                Resolve,
                ME.counters(Prop::Vanilla, CounterKind::PlusOne, 1),
            ]),
    ];
}
