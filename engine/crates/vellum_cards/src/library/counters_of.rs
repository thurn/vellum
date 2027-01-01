//! "Put its counters on [a permanent]" ([`vellum_card::CounterEffect::PutCountersOf`]), which reads the
//! counters a permanent had as it last existed ([CR 608.2h]): "if it’s no longer in that zone
//! ... the effect uses the object’s last known information", and "whenever you put one or more
//! counters", which asks who put them ([CR 122.6a]).
//!
//! [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
//! [CR 122.6a]: https://yawgatog.com/resources/magic-rules/#R1226a

use vellum_engine::state::CounterKind;
use vellum_scenario::{P0, P1, Permanent, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, stack};

use crate::{names, props};

const COLONY: &str = names::BUZZARD_WASP_COLONY;
const HEI_BAI: &str = names::HEI_BAI_SPIRIT_OF_BALANCE;
const GENERAL: &str = names::EARTH_KINGDOM_GENERAL;
const CREATURE: &str = props::GREEN_CREATURE.card;
const BOLT: &str = names::LIGHTNING_BOLT;
const GROWTH: &str = names::BATTLEGROWTH;

/// Buzzard-Wasp Colony is given as many counters of each kind as the creature that died had,
/// and Hei Bai's target as many as Hei Bai had.
pub const COUNTERS_OF: &[Scenario] = &[
    Scenario::new("Buzzard-Wasp Colony gets each kind of counter a creature died with")
        .interaction(&[BOLT, GROWTH])
        .permanents(
            P0,
            &[Permanent::new(CREATURE).counters(CounterKind::Flying, 1)],
        )
        .battlefield(P0, &[COLONY, names::MOUNTAIN, names::FOREST])
        .hand(P0, &[BOLT, GROWTH])
        .actions(&[
            ME.casts(GROWTH),
            ME.targets(CREATURE),
            Resolve,
            ME.casts(BOLT),
            ME.targets(CREATURE),
            Resolve,
            stack(1),
            Resolve,
            ME.counters(COLONY, CounterKind::PlusOne, 1),
            ME.counters(COLONY, CounterKind::Flying, 1),
        ]),
    Scenario::new("Buzzard-Wasp Colony ignores a creature that died with no counters")
        .interaction(&[BOLT])
        .battlefield(P0, &[COLONY, CREATURE, names::MOUNTAIN])
        .hand(P0, &[BOLT])
        .actions(&[
            ME.casts(BOLT),
            ME.targets(CREATURE),
            Resolve,
            stack(0),
            ME.pt(COLONY, 2, 2),
        ]),
    Scenario::new("Hei Bai leaves and its counters are put on the target creature")
        .interaction(&[names::UNMAKE])
        .permanents(
            P0,
            &[Permanent::new(HEI_BAI).counters(CounterKind::PlusOne, 2)],
        )
        .battlefield(P0, &[CREATURE, names::PLAINS, names::PLAINS, names::PLAINS])
        .hand(P0, &[names::UNMAKE])
        .actions(&[
            ME.casts(names::UNMAKE),
            ME.targets(HEI_BAI),
            Resolve,
            stack(1),
            Resolve,
            ME.counters(CREATURE, CounterKind::PlusOne, 2),
        ]),
];

/// Earth Kingdom General's "Whenever you put one or more +1/+1 counters on a creature, you may
/// gain that much life": counters its controller puts on any player's creature, and none that
/// an opponent puts.
pub const YOU_PUT: &[Scenario] = &[
    Scenario::new("Putting a counter on an opponent's creature gains its controller 1 life")
        .interaction(&[GROWTH])
        .battlefield(P0, &[GENERAL, names::FOREST])
        .battlefield(P1, &[CREATURE])
        .hand(P0, &[GROWTH])
        .actions(&[
            ME.casts(GROWTH),
            ME.targets(CREATURE),
            Resolve,
            stack(1),
            Resolve,
            ME.yes(),
            ME.life(21),
        ]),
    Scenario::new("An opponent putting a counter on the General's own side triggers nothing")
        .interaction(&[GROWTH])
        .battlefield(P0, &[GENERAL])
        .battlefield(P1, &[names::FOREST])
        .hand(P1, &[GROWTH])
        .actions(&[
            // With nothing to do but pass, both players let it resolve.
            THEM.casts(GROWTH),
            stack(0),
            ME.counters(GENERAL, CounterKind::PlusOne, 1),
            ME.life(20),
        ]),
];

/// Enduring Scalelord's "Whenever one or more +1/+1 counters are put on another creature you
/// control" triggers once for each creature one spell puts counters on, as its ruling says
/// (see CR 603.2c).
pub const EACH_CREATURE: &[Scenario] =
    &[
        Scenario::new(
            "Enduring Scalelord triggers once for each creature a spell puts counters on",
        )
        .interaction(&[names::INSPIRING_ROAR])
        .battlefield(
            P0,
            &[
                names::ENDURING_SCALELORD,
                CREATURE,
                CREATURE,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
            ],
        )
        .hand(P0, &[names::INSPIRING_ROAR])
        .actions(&[
            ME.casts(names::INSPIRING_ROAR),
            Resolve,
            stack(2),
            Resolve,
            ME.yes(),
            Resolve,
            ME.yes(),
            ME.counters(names::ENDURING_SCALELORD, CounterKind::PlusOne, 3),
        ]),
    ];

/// This module's scenarios by the card that has the effect, which the oracles play as that
/// card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (COLONY, &[COUNTERS_OF[0], COUNTERS_OF[1]]),
    (HEI_BAI, &[COUNTERS_OF[2]]),
    (GENERAL, YOU_PUT),
    (names::ENDURING_SCALELORD, EACH_CREATURE),
];
