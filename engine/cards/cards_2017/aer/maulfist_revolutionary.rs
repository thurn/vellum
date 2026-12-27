// Generated from the card store by `just card header`: notes go below the end marker.
//! Maulfist Revolutionary {1}{G}{G}
//! Creature — Human Warrior, 3/3
//!
//! Trample
//! When this creature enters or dies, for each kind of counter on target permanent or player, give
//! that permanent or player another counter of that kind.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static PERMANENT_OR_PLAYER: TargetSpec =
    TargetSpec::one(TargetKind::PermanentOrPlayer, Filter::Any);
static ADD_EACH: Effect = add_each_counter_kind(Recipients::target(vellum_card::SpecIx::new(0)));

pub static CARD: CardDef = Printed::MaulfistRevolutionary
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&PERMANENT_OR_PLAYER)
            .effect(&ADD_EACH),
        Ability::triggered(&Trigger::DIES)
            .target(&PERMANENT_OR_PLAYER)
            .effect(&ADD_EACH)
            .in_paragraph_before(),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const REV: &str = "Maulfist Revolutionary";
    const BEARS: &str = "Grizzly Bears";
    const FOREST: &str = "Forest";
    const MOUNTAIN: &str = "Mountain";
    const BOLT: &str = "Lightning Bolt";

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("entering gives a permanent one more +1/+1 counter")
            .hand(P0, &[REV])
            .battlefield(P0, &[FOREST, FOREST, FOREST])
            .permanents(
                P0,
                &[Permanent::new(BEARS).counters(CounterKind::PlusOne, 2)],
            )
            .actions(&[
                ME.casts(REV),
                Resolve,
                ME.targets(BEARS),
                Resolve,
                ME.counters(BEARS, CounterKind::PlusOne, 3),
            ]),
        Scenario::new("dying gives a player one more of each counter kind")
            .interaction(&[BOLT])
            .battlefield(P0, &[REV])
            .player_counters(
                P0,
                &[
                    Counters {
                        kind: CounterKind::Energy,
                        count: 1,
                    },
                    Counters {
                        kind: CounterKind::Poison,
                        count: 2,
                    },
                ],
            )
            .hand(P1, &[BOLT])
            .battlefield(P1, &[MOUNTAIN])
            .actions(&[
                THEM.casts(BOLT),
                THEM.targets(REV),
                Resolve,
                ME.targets_player(ME),
                Resolve,
                ME.player_counters(CounterKind::Energy, 2),
                ME.player_counters(CounterKind::Poison, 3),
            ]),
        Scenario::new("does nothing if its target leaves before resolution")
            .interaction(&[BOLT])
            .hand(P0, &[REV])
            .battlefield(P0, &[FOREST, FOREST, FOREST])
            .permanents(
                P0,
                &[Permanent::new(BEARS).counters(CounterKind::PlusOne, 1)],
            )
            .hand(P1, &[BOLT])
            .battlefield(P1, &[MOUNTAIN])
            .actions(&[
                ME.casts(REV),
                Resolve,
                ME.targets(BEARS),
                THEM.casts(BOLT),
                THEM.targets(BEARS),
                Resolve,
                ME.has(Zone::Graveyard, BEARS, 1),
            ]),
    ];
}
