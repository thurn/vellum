// Generated from the card store by `just card header`: notes go below the end marker.
//! Skyship Plunderer {1}{U}
//! Creature — Human Pirate, 2/1
//!
//! Flying
//! Whenever this creature deals combat damage to a player, for each kind of counter on target
//! permanent or player, give that permanent or player another counter of that kind.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static PERMANENT_OR_PLAYER: TargetSpec =
    TargetSpec::one(TargetKind::PermanentOrPlayer, Filter::Any);

pub static CARD: CardDef = Printed::SkyshipPlunderer
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .target(&PERMANENT_OR_PLAYER)
            .effect(&add_each_counter_kind(Recipients::target(
                vellum_card::SpecIx::new(0),
            ))),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const PLUNDERER: &str = "Skyship Plunderer";
    const BEARS: &str = "Grizzly Bears";

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("gives a creature one more +1/+1 counter, not double")
            .permanents(
                P0,
                &[
                    Permanent::new(PLUNDERER),
                    Permanent::new(BEARS).counters(CounterKind::PlusOne, 2),
                ],
            )
            .actions(&[
                ME.attacks_with(PLUNDERER),
                ME.done_attacking(),
                ME.targets(BEARS),
                Resolve,
                ME.counters(BEARS, CounterKind::PlusOne, 3),
            ]),
        Scenario::new("gives a player one more energy and poison counter simultaneously")
            .battlefield(P0, &[PLUNDERER])
            .player_counters(
                P0,
                &[
                    Counters {
                        kind: CounterKind::Energy,
                        count: 2,
                    },
                    Counters {
                        kind: CounterKind::Poison,
                        count: 1,
                    },
                ],
            )
            .actions(&[
                ME.attacks_with(PLUNDERER),
                ME.targets_player(ME),
                Resolve,
                ME.player_counters(CounterKind::Energy, 3),
                ME.player_counters(CounterKind::Poison, 2),
            ]),
        Scenario::new("may target a creature with no counters")
            .battlefield(P0, &[PLUNDERER, BEARS])
            .actions(&[
                ME.attacks_with(PLUNDERER),
                ME.done_attacking(),
                ME.targets(BEARS),
                Resolve,
                ME.counters(BEARS, CounterKind::PlusOne, 0),
            ]),
    ];
}
