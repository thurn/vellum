//! Undying ([CR 702.93a](https://yawgatog.com/resources/magic-rules/#R70293a)): "When this
//! permanent is put into a graveyard from the battlefield, if it had no +1/+1 counters on it,
//! return it to the battlefield under its owner's control with a +1/+1 counter on it."

use vellum_engine::Zone;
use vellum_engine::state::CounterKind;
use vellum_scenario::{P0, P1, Permanent, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM};

use crate::names;

/// A 3/2 with undying that enters tapped and makes target opponent lose 2 life as it enters.
pub const MESSENGER: &str = names::GERALFS_MESSENGER;

/// The returned creature is a new object (see CR 400.7): it enters tapped again and its enters
/// ability triggers again. With the +1/+1 counter it returned with, it does not return a
/// second time.
///
/// Undying returns the card under its owner's control, so a creature an opponent stole and then
/// destroyed comes back to its owner.
pub const SCENARIOS: &[Scenario] = &[
    Scenario::new("An undying creature returns once with a +1/+1 counter and enters again")
        .interaction(&[names::DAMN])
        .battlefield(P0, &[names::SWAMP; 7])
        .hand(P0, &[MESSENGER, names::DAMN, names::DAMN])
        .actions(&[
            ME.casts(MESSENGER),
            Resolve,
            ME.tapped(MESSENGER, 1),
            Resolve,
            THEM.life(18),
            ME.casts(names::DAMN),
            Resolve,
            ME.has(Zone::Graveyard, MESSENGER, 1),
            Resolve,
            ME.controls(MESSENGER, 1),
            ME.tapped(MESSENGER, 1),
            ME.counters(MESSENGER, CounterKind::PlusOne, 1),
            ME.pt(MESSENGER, 4, 3),
            Resolve,
            THEM.life(16),
            ME.casts(names::DAMN),
            Resolve,
            ME.has(Zone::Graveyard, MESSENGER, 1),
            ME.controls(MESSENGER, 0),
            THEM.life(16),
        ]),
    Scenario::new("An undying creature returns under its owner's control")
        .interaction(&[names::CONTROL_MAGIC, names::DAMN])
        .battlefield(
            P0,
            &[
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::SWAMP,
                names::SWAMP,
            ],
        )
        .permanents(P1, &[Permanent::new(MESSENGER)])
        .hand(P0, &[names::CONTROL_MAGIC, names::DAMN])
        .actions(&[
            ME.casts(names::CONTROL_MAGIC),
            Resolve,
            ME.controls(MESSENGER, 1),
            ME.casts(names::DAMN),
            Resolve,
            THEM.has(Zone::Graveyard, MESSENGER, 1),
            Resolve,
            THEM.controls(MESSENGER, 1),
            ME.controls(MESSENGER, 0),
            Resolve,
            ME.life(18),
        ]),
];

/// Undying reads the counters the creature had before the state-based check that put it into
/// the graveyard ([CR 704.8](https://yawgatog.com/resources/magic-rules/#R7048)), so Young
/// Wolf that dies with a +1/+1 counter stays there, though -1/-1 counters would have cancelled
/// it in the same check.
pub const CANCEL_SCENARIOS: &[Scenario] =
    &[
        Scenario::new("Undying sees the +1/+1 counter of a Young Wolf that -1/-1 counters kill")
            .interaction(&[names::SKINRENDER])
            .battlefield(P0, &[names::SWAMP; 4])
            .permanents(
                P0,
                &[Permanent::new(names::YOUNG_WOLF).counters(CounterKind::PlusOne, 1)],
            )
            .hand(P0, &[names::SKINRENDER])
            .actions(&[
                ME.casts(names::SKINRENDER),
                Resolve,
                ME.targets(names::YOUNG_WOLF),
                Resolve,
                ME.has(Zone::Graveyard, names::YOUNG_WOLF, 1),
                ME.controls(names::YOUNG_WOLF, 0),
            ]),
    ];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (MESSENGER, SCENARIOS),
    (names::YOUNG_WOLF, CANCEL_SCENARIOS),
];
