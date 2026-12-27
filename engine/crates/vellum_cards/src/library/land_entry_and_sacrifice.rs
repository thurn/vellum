//! Scenarios for extra land plays, landfall and counters given as a permanent enters.

use vellum_engine::Zone;
use vellum_engine::card::{Castings, FaceIx};
use vellum_engine::state::CounterKind;
use vellum_scenario::{Action, P0, P1, P2, Permanent, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM};

use crate::names::{
    ALADDIN, AWAKEN_THE_WOODS, CLONE, COLOSSAL_DREADMAW, DARKSTEEL_CITADEL, DOUBLE_MAJOR,
    ELEMENTAL_UPRISING, FOREST, GIANT_GROWTH, GRIZZLY_BEARS, ISLAND, LLANOWAR_ELVES, MOUNTAIN,
    MYRIAD_CONSTRUCT, NAHIRIS_LITHOFORMING, NISSA_OF_SHADOWED_BOUGHS, PHANTASMAL_IMAGE, PLAINS,
    REANIMATE, SCUTE_SWARM, SOL_RING, SPRINGMANTLE_CLERIC, SWAMP, TURNTIMBER_SERPENTINE_WOOD,
    TURNTIMBER_SYMBIOSIS, WASTES,
};

const MYRIAD: &str = MYRIAD_CONSTRUCT;
const NISSA: &str = NISSA_OF_SHADOWED_BOUGHS;
const CLERIC: &str = SPRINGMANTLE_CLERIC;
const NAHIRI: &str = NAHIRIS_LITHOFORMING;
const SYMBIOSIS: &str = TURNTIMBER_SYMBIOSIS;
const WOOD: &str = TURNTIMBER_SERPENTINE_WOOD;

const MYRIAD_SCENARIOS: &[Scenario] = &[
    Scenario::new("Kicked Myriad Construct counts both opponents' nonbasic lands")
        .interaction(&[DARKSTEEL_CITADEL])
        .seats(3)
        .battlefield(
            P0,
            &[
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
                DARKSTEEL_CITADEL,
            ],
        )
        .battlefield(P1, &[DARKSTEEL_CITADEL, ISLAND])
        .battlefield(P2, &[DARKSTEEL_CITADEL, PLAINS])
        .hand(P0, &[MYRIAD, FOREST])
        .actions(&[
            Action::Cast {
                player: P0,
                card: MYRIAD,
                face: FaceIx::FRONT,
                costs: Castings::only(0),
            },
            Resolve,
            ME.counters(MYRIAD, CounterKind::PlusOne, 2),
        ]),
    Scenario::new("A copy of the kicked Myriad Construct spell also enters kicked")
        .interaction(&[DARKSTEEL_CITADEL, DOUBLE_MAJOR])
        .battlefield(
            P0,
            &[
                MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, FOREST,
                ISLAND,
            ],
        )
        .battlefield(P1, &[DARKSTEEL_CITADEL])
        .hand(P0, &[MYRIAD, DOUBLE_MAJOR, PLAINS])
        .actions(&[
            Action::Cast {
                player: P0,
                card: MYRIAD,
                face: FaceIx::FRONT,
                costs: Castings::only(0),
            },
            ME.casts(DOUBLE_MAJOR),
            Resolve,
            Resolve,
            ME.token_pt(MYRIAD, 5, 5),
        ]),
    Scenario::new("A spell targeting Myriad Construct leaves tokens for its last power")
        .interaction(&[GIANT_GROWTH])
        .permanents(
            P0,
            &[
                Permanent::new(MYRIAD).counters(CounterKind::PlusOne, 2),
                Permanent::new(FOREST),
            ],
        )
        .hand(P0, &[GIANT_GROWTH, FOREST])
        .actions(&[
            ME.casts(GIANT_GROWTH),
            Resolve,
            ME.controls(MYRIAD, 0),
            ME.controls("Construct Token", 6),
        ]),
    Scenario::new("Myriad Construct still makes tokens after its controller loses it")
        .interaction(&[ALADDIN, GIANT_GROWTH])
        .battlefield(P0, &[MYRIAD, FOREST])
        .battlefield(P1, &[ALADDIN, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[GIANT_GROWTH, ISLAND])
        .actions(&[
            ME.casts(GIANT_GROWTH),
            ME.targets(MYRIAD),
            THEM.activates(ALADDIN, 0),
            Resolve,
            Resolve,
            THEM.controls(MYRIAD, 1),
            ME.controls("Construct Token", 4),
        ]),
];

const NAHIRI_LAND_TOKENS: Scenario =
    Scenario::new("Lithoforming can sacrifice two of three identical land tokens")
        .interaction(&[AWAKEN_THE_WOODS])
        .battlefield(
            P0,
            &[
                FOREST, FOREST, FOREST, FOREST, FOREST, FOREST, FOREST, MOUNTAIN, MOUNTAIN,
            ],
        )
        .hand(P0, &[AWAKEN_THE_WOODS, NAHIRI, PLAINS])
        .library(P0, &[SWAMP, WASTES, GRIZZLY_BEARS])
        .actions(&[
            ME.casts(AWAKEN_THE_WOODS),
            ME.x(3),
            Resolve,
            ME.casts(NAHIRI),
            ME.x(2),
            Resolve,
            ME.picks("Forest Dryad Token"),
            ME.picks("Forest Dryad Token"),
            ME.controls("Forest Dryad Token", 1),
            ME.has(Zone::Hand, SWAMP, 1),
            ME.has(Zone::Hand, WASTES, 1),
            ME.has(Zone::Hand, GRIZZLY_BEARS, 0),
        ]);

const NAHIRI_SCENARIOS: &[Scenario] = &[
    Scenario::new("Lithoforming draws for the sacrificed lands and grants the full X land plays")
        .interaction(&[SOL_RING])
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, SOL_RING, SOL_RING])
        .hand(P0, &[NAHIRI, FOREST, ISLAND, PLAINS])
        .library(P0, &[SWAMP, WASTES, GRIZZLY_BEARS])
        .actions(&[
            ME.casts(NAHIRI),
            ME.x(4),
            Resolve,
            ME.controls(MOUNTAIN, 0),
            ME.has(Zone::Hand, SWAMP, 1),
            ME.has(Zone::Hand, WASTES, 1),
            ME.has(Zone::Hand, GRIZZLY_BEARS, 0),
            ME.plays(FOREST),
            ME.plays(ISLAND),
            ME.plays(PLAINS),
            ME.plays(SWAMP),
            ME.plays(WASTES),
            ME.tapped(WASTES, 1),
        ]),
    Scenario::new("Lithoforming with X zero still makes lands enter tapped")
        .battlefield(P0, &[MOUNTAIN; 3])
        .hand(P0, &[NAHIRI, FOREST, PLAINS])
        .library(P0, &[GRIZZLY_BEARS])
        .actions(&[
            ME.casts(NAHIRI),
            ME.x(0),
            Resolve,
            ME.controls(MOUNTAIN, 3),
            ME.has(Zone::Hand, GRIZZLY_BEARS, 0),
            ME.plays(FOREST),
            ME.tapped(FOREST, 1),
        ]),
    NAHIRI_LAND_TOKENS,
    Scenario::new("Two Lithoformings each grant an extra land play")
        .battlefield(
            P0,
            &[
                MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, FOREST, ISLAND,
            ],
        )
        .hand(P0, &[NAHIRI, NAHIRI, FOREST, ISLAND, PLAINS])
        .library(P0, &[SWAMP, WASTES])
        .actions(&[
            ME.casts(NAHIRI),
            ME.x(1),
            Resolve,
            ME.picks(FOREST),
            ME.casts(NAHIRI),
            ME.x(1),
            Resolve,
            ME.picks(ISLAND),
            ME.plays(FOREST),
            ME.plays(ISLAND),
            ME.plays(PLAINS),
            ME.tapped(PLAINS, 1),
        ]),
];

const NISSA_SCENARIOS: &[Scenario] = &[
    Scenario::new("A land entering under Nissa's controller adds loyalty")
        .battlefield(P0, &[NISSA])
        .hand(P0, &[FOREST])
        .actions(&[ME.plays(FOREST), Resolve, ME.has_loyalty(NISSA, 5)]),
    Scenario::new("Nissa untaps a land and can make it an Elemental")
        .permanents(
            P0,
            &[Permanent::new(NISSA), Permanent::new(FOREST).tapped()],
        )
        .hand(P0, &[ISLAND])
        .actions(&[
            ME.activates(NISSA, 1),
            Resolve,
            ME.yes(),
            ME.pt(FOREST, 3, 3),
            ME.tapped(FOREST, 0),
        ]),
    Scenario::new("Nissa's choice includes both the hand and the graveyard")
        .interaction(&[LLANOWAR_ELVES])
        .permanents(
            P0,
            &[
                Permanent::new(NISSA).counters(CounterKind::Loyalty, 6),
                Permanent::new(FOREST),
                Permanent::new(FOREST),
            ],
        )
        .hand(P0, &[GRIZZLY_BEARS, ISLAND])
        .graveyard(P0, &[LLANOWAR_ELVES])
        .actions(&[
            ME.activates(NISSA, 2),
            Resolve,
            ME.picks_up_to(GRIZZLY_BEARS),
            ME.counters(GRIZZLY_BEARS, CounterKind::PlusOne, 2),
            ME.has(Zone::Graveyard, LLANOWAR_ELVES, 1),
        ]),
    Scenario::new("An animated land counts toward Nissa's mana value limit")
        .interaction(&[ELEMENTAL_UPRISING])
        .permanents(
            P0,
            &[
                Permanent::new(NISSA).counters(CounterKind::Loyalty, 6),
                Permanent::new(FOREST),
                Permanent::new(FOREST),
            ],
        )
        .hand(P0, &[ELEMENTAL_UPRISING, ISLAND])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .actions(&[
            ME.casts(ELEMENTAL_UPRISING),
            Resolve,
            ME.activates(NISSA, 2),
            Resolve,
            ME.picks_up_to(GRIZZLY_BEARS),
            ME.counters(GRIZZLY_BEARS, CounterKind::PlusOne, 2),
        ]),
    Scenario::new("Nissa's controller may decline the hand or graveyard choice")
        .interaction(&[LLANOWAR_ELVES])
        .permanents(
            P0,
            &[
                Permanent::new(NISSA).counters(CounterKind::Loyalty, 6),
                Permanent::new(FOREST),
            ],
        )
        .hand(P0, &[LLANOWAR_ELVES, ISLAND])
        .actions(&[
            ME.activates(NISSA, 2),
            Resolve,
            ME.done_picking(),
            ME.has(Zone::Hand, LLANOWAR_ELVES, 1),
        ]),
];

const CLERIC_SCENARIOS: &[Scenario] = &[
    Scenario::new("Four colors and one colorless mana give the Cleric four counters")
        .battlefield(P0, &[FOREST, ISLAND, SWAMP, MOUNTAIN, WASTES])
        .hand(P0, &[CLERIC, PLAINS])
        .actions(&[
            ME.casts(CLERIC),
            Resolve,
            ME.counters(CLERIC, CounterKind::PlusOne, 4),
        ]),
    Scenario::new("The Cleric counts repeated mana of one color once")
        .battlefield(P0, &[FOREST; 5])
        .hand(P0, &[CLERIC, ISLAND])
        .actions(&[
            ME.casts(CLERIC),
            Resolve,
            ME.counters(CLERIC, CounterKind::PlusOne, 1),
        ]),
    Scenario::new("A reanimated Cleric receives no counters")
        .interaction(&[REANIMATE])
        .battlefield(P0, &[SWAMP])
        .hand(P0, &[REANIMATE, ISLAND])
        .graveyard(P0, &[CLERIC])
        .actions(&[
            ME.casts(REANIMATE),
            Resolve,
            ME.counters(CLERIC, CounterKind::PlusOne, 0),
        ]),
    Scenario::new("A Clone of the Cleric counts the mana spent on Clone")
        .interaction(&[CLONE])
        .battlefield(P0, &[ISLAND; 4])
        .battlefield(P1, &[CLERIC])
        .hand(P0, &[CLONE, FOREST])
        .actions(&[
            ME.casts(CLONE),
            Resolve,
            ME.picks_up_to(CLERIC),
            ME.pt(CLERIC, 3, 4),
        ]),
];

const SYMBIOSIS_SCENARIOS: &[Scenario] = &[
    Scenario::new("Symbiosis counts the Image's library mana value before it copies a creature")
        .interaction(&[PHANTASMAL_IMAGE])
        .battlefield(P0, &[FOREST; 7])
        .battlefield(P1, &[COLOSSAL_DREADMAW])
        .hand(P0, &[SYMBIOSIS, ISLAND])
        .library(
            P0,
            &[
                PHANTASMAL_IMAGE,
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
                SWAMP,
            ],
        )
        .actions(&[
            ME.casts(SYMBIOSIS),
            Resolve,
            ME.picks_up_to(PHANTASMAL_IMAGE),
            ME.picks_up_to(COLOSSAL_DREADMAW),
            ME.pt(COLOSSAL_DREADMAW, 9, 9),
            THEM.pt(COLOSSAL_DREADMAW, 6, 6),
            ME.library_top(&[SWAMP]),
        ]),
    Scenario::new("Symbiosis gives a creature of mana value three all three counters")
        .interaction(&[SCUTE_SWARM])
        .battlefield(P0, &[FOREST; 7])
        .hand(P0, &[SYMBIOSIS, ISLAND])
        .library(P0, &[SCUTE_SWARM, MOUNTAIN])
        .actions(&[
            ME.casts(SYMBIOSIS),
            Resolve,
            ME.picks_up_to(SCUTE_SWARM),
            ME.counters(SCUTE_SWARM, CounterKind::PlusOne, 3),
        ]),
    Scenario::new("Symbiosis puts an expensive creature onto the battlefield with no counters")
        .battlefield(P0, &[FOREST; 7])
        .hand(P0, &[SYMBIOSIS, ISLAND])
        .library(P0, &[COLOSSAL_DREADMAW, MOUNTAIN])
        .actions(&[
            ME.casts(SYMBIOSIS),
            Resolve,
            ME.picks_up_to(COLOSSAL_DREADMAW),
            ME.counters(COLOSSAL_DREADMAW, CounterKind::PlusOne, 0),
        ]),
    Scenario::new("Declining Symbiosis puts all seven looked-at cards on the bottom")
        .battlefield(P0, &[FOREST; 7])
        .hand(P0, &[SYMBIOSIS, ISLAND])
        .library(
            P0,
            &[
                GRIZZLY_BEARS,
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
                SWAMP,
            ],
        )
        .actions(&[
            ME.casts(SYMBIOSIS),
            Resolve,
            ME.done_picking(),
            ME.library_top(&[SWAMP]),
        ]),
    Scenario::new("Paying life makes Turntimber Wood enter untapped")
        .hand(P0, &[SYMBIOSIS])
        .actions(&[
            ME.plays(SYMBIOSIS),
            ME.yes(),
            ME.life(17),
            ME.tapped(WOOD, 0),
        ]),
    Scenario::new("Declining to pay life makes Turntimber Wood enter tapped")
        .hand(P0, &[SYMBIOSIS])
        .actions(&[
            ME.plays(SYMBIOSIS),
            ME.no(),
            ME.life(20),
            ME.tapped(WOOD, 1),
        ]),
];

const VENTS: &str = crate::names::STEAM_VENTS;
const MISTY: &str = crate::names::MISTY_RAINFOREST;
const RESTORE: &str = crate::names::RESTORE;
const RECLAMATION: &str = crate::names::SPLENDID_RECLAMATION;

const SHOCK_LANDS: &[Scenario] = &[
    Scenario::new("Steam Vents found by Misty Rainforest enters untapped for two life")
        .interaction(&[MISTY])
        .battlefield(P0, &[MISTY])
        .library(P0, &[VENTS, FOREST])
        .actions(&[
            ME.activates(MISTY, 0),
            Resolve,
            ME.picks_up_to(VENTS),
            ME.yes(),
            ME.life(17),
            ME.controls(VENTS, 1),
            ME.tapped(VENTS, 0),
        ]),
    Scenario::new("Steam Vents found by Misty Rainforest enters tapped without payment")
        .interaction(&[MISTY])
        .battlefield(P0, &[MISTY])
        .library(P0, &[VENTS, FOREST])
        .actions(&[
            ME.activates(MISTY, 0),
            Resolve,
            ME.picks_up_to(VENTS),
            ME.no(),
            ME.life(19),
            ME.tapped(VENTS, 1),
        ]),
    Scenario::new("At one life the player fetching Steam Vents cannot pay")
        .interaction(&[MISTY])
        .life(P0, 2)
        .battlefield(P0, &[MISTY])
        .library(P0, &[VENTS, FOREST])
        .actions(&[
            ME.activates(MISTY, 0),
            Resolve,
            ME.picks_up_to(VENTS),
            ME.life(1),
            ME.tapped(VENTS, 1),
        ]),
    Scenario::new("Restore lets the new controller of Steam Vents pay two life")
        .interaction(&[RESTORE])
        .battlefield(P0, &[FOREST, FOREST])
        .hand(P0, &[RESTORE])
        .graveyard(P1, &[VENTS])
        .actions(&[
            ME.casts(RESTORE),
            Resolve,
            ME.yes(),
            ME.life(18),
            THEM.life(20),
            ME.controls(VENTS, 1),
            ME.tapped(VENTS, 0),
        ]),
    // Paying does not undo the spell's instruction to return the lands tapped.
    Scenario::new("Splendid Reclamation asks separately for each Steam Vents")
        .interaction(&[RECLAMATION])
        .battlefield(P0, &[FOREST, FOREST, FOREST, FOREST])
        .hand(P0, &[RECLAMATION])
        .graveyard(P0, &[VENTS, VENTS])
        .actions(&[
            ME.casts(RECLAMATION),
            Resolve,
            ME.yes(),
            ME.no(),
            ME.life(18),
            ME.tapped(VENTS, 2),
        ]),
    Scenario::new("Paying for one Steam Vents leaves too little life for the second")
        .interaction(&[RECLAMATION])
        .life(P0, 3)
        .battlefield(P0, &[FOREST, FOREST, FOREST, FOREST])
        .hand(P0, &[RECLAMATION])
        .graveyard(P0, &[VENTS, VENTS])
        .actions(&[
            ME.casts(RECLAMATION),
            Resolve,
            ME.yes(),
            ME.life(1),
            ME.tapped(VENTS, 2),
        ]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (VENTS, SHOCK_LANDS),
    (MYRIAD, MYRIAD_SCENARIOS),
    (NAHIRI, NAHIRI_SCENARIOS),
    (NISSA, NISSA_SCENARIOS),
    (CLERIC, CLERIC_SCENARIOS),
    (SYMBIOSIS, SYMBIOSIS_SCENARIOS),
];
