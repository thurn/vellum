//! Sequential choices about the same card: Bison Whistle's private look followed by ordered
//! offers, Hei Bai's reveal-until Shrine with shuffle, Jet's dig onto the battlefield tapped and
//! attacking, Nyla's linked exile with intervening Clue check, and Grasping Tentacles' mill then
//! non-targeting choice from the target opponent's entire graveyard.

use vellum_engine::Zone;
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM};

use crate::names;

const BISON_WHISTLE: &str = "Bison Whistle";
const BISON: &str = "Appa, Loyal Sky Bison";
const HEI_BAI: &str = "Hei Bai, Forest Guardian";
const JET: &str = "Jet, Rebel Leader";
const NYLA: &str = "Nyla, Shirshu Sleuth";
const GRASPING_TENTACLES: &str = "Grasping Tentacles";
const SHRINE: &str = names::HONDEN_OF_SEEING_WINDS;
const BEARS: &str = names::GRIZZLY_BEARS;
const ORNITHOPTER: &str = names::ORNITHOPTER;
const SOL_RING: &str = names::SOL_RING;
const FOREST: &str = names::FOREST;
const ISLAND: &str = names::ISLAND;
const SWAMP: &str = names::SWAMP;

pub const BISON_SCENARIOS: &[Scenario] = &[
    Scenario::new("Bison Whistle puts a Bison onto the battlefield")
        .interaction(&[BISON])
        .battlefield(P0, &[BISON_WHISTLE, FOREST])
        .library(P0, &[BISON])
        .actions(&[
            ME.activates(BISON_WHISTLE, 0),
            Resolve,
            ME.yes(),
            ME.has(Zone::Battlefield, BISON, 1),
            ME.has_cards(Zone::Hand, 0),
            ME.has_cards(Zone::Graveyard, 0),
        ]),
    Scenario::new("Bison Whistle declining Bison still offers creature to hand")
        .interaction(&[BISON])
        .battlefield(P0, &[BISON_WHISTLE, FOREST])
        .library(P0, &[BISON])
        .actions(&[
            ME.activates(BISON_WHISTLE, 0),
            Resolve,
            ME.no(),
            ME.yes(),
            ME.has(Zone::Hand, BISON, 1),
            ME.has(Zone::Battlefield, BISON, 0),
        ]),
    Scenario::new("Bison Whistle declining creature skips graveyard offer")
        .battlefield(P0, &[BISON_WHISTLE, FOREST])
        .library(P0, &[BEARS])
        .actions(&[
            ME.activates(BISON_WHISTLE, 0),
            Resolve,
            ME.no(),
            ME.has_cards(Zone::Library, 1),
            ME.has_cards(Zone::Graveyard, 0),
            ME.has_cards(Zone::Hand, 0),
        ]),
    Scenario::new("Bison Whistle offers graveyard for noncreature")
        .battlefield(P0, &[BISON_WHISTLE, FOREST])
        .library(P0, &[FOREST])
        .actions(&[
            ME.activates(BISON_WHISTLE, 0),
            Resolve,
            ME.yes(),
            ME.has(Zone::Graveyard, FOREST, 1),
        ]),
    Scenario::new("Bison Whistle on empty library does nothing")
        .battlefield(P0, &[BISON_WHISTLE, FOREST])
        .library(P0, &[])
        .actions(&[
            ME.activates(BISON_WHISTLE, 0),
            Resolve,
            ME.has_cards(Zone::Graveyard, 0),
            ME.has_cards(Zone::Hand, 0),
        ]),
];

pub const HEI_BAI_SCENARIOS: &[Scenario] = &[
    Scenario::new("Hei Bai reveals until Shrine and puts it onto battlefield")
        .interaction(&[SHRINE])
        .battlefield(P0, &[FOREST, FOREST, FOREST, FOREST])
        .hand(P0, &[HEI_BAI])
        .library(P0, &[ISLAND, SHRINE, FOREST])
        .actions(&[
            ME.casts(HEI_BAI),
            Resolve,
            Resolve,
            ME.yes(),
            ME.has(Zone::Battlefield, SHRINE, 1),
        ]),
    Scenario::new("Hei Bai with no Shrine asks nothing and shuffles")
        .battlefield(P0, &[FOREST, FOREST, FOREST, FOREST])
        .hand(P0, &[HEI_BAI])
        .library(P0, &[ISLAND, FOREST])
        .actions(&[
            ME.casts(HEI_BAI),
            Resolve,
            ME.has(Zone::Battlefield, HEI_BAI, 1),
            ME.has_cards(Zone::Library, 2),
        ]),
];

pub const JET_SCENARIOS: &[Scenario] =
    &[
        Scenario::new("Jet puts small creature from shortened library tapped and attacking")
            .battlefield(P0, &[JET])
            .library(P0, &[ISLAND, BEARS])
            .actions(&[
                ME.attacks_with(JET),
                Resolve,
                ME.yes(),
                ME.has(Zone::Battlefield, BEARS, 1),
                ME.tapped(BEARS, 1),
            ]),
    ];

pub const NYLA_SCENARIOS: &[Scenario] =
    &[
        Scenario::new("Nyla exiles creature from graveyard and creates Clues")
            .battlefield(P0, &[SWAMP, SWAMP, SWAMP, SWAMP, SWAMP])
            .hand(P0, &[NYLA])
            .graveyard(P0, &[BEARS])
            .actions(&[
                ME.casts(NYLA),
                Resolve,
                ME.target_count(1),
                Resolve,
                ME.has(Zone::Exile, BEARS, 1),
                ME.life(18),
            ]),
    ];

pub const GRASPING_SCENARIOS: &[Scenario] = &[
    Scenario::new("Grasping Tentacles mills shortened library and takes prior artifact")
        .interaction(&[SOL_RING])
        .battlefield(P0, &[ISLAND, SWAMP, FOREST])
        .hand(P0, &[GRASPING_TENTACLES, FOREST])
        .library(P1, &[ISLAND, FOREST])
        .graveyard(P1, &[SOL_RING])
        .actions(&[
            ME.casts(GRASPING_TENTACLES),
            Resolve,
            ME.yes(),
            ME.controls(SOL_RING, 1),
            THEM.has_cards(Zone::Library, 0),
        ]),
    Scenario::new("Grasping Tentacles on empty library still takes prior artifact")
        .battlefield(P0, &[ISLAND, SWAMP, FOREST])
        .hand(P0, &[GRASPING_TENTACLES, FOREST])
        .graveyard(P1, &[ORNITHOPTER])
        .actions(&[
            ME.casts(GRASPING_TENTACLES),
            Resolve,
            ME.yes(),
            ME.controls(ORNITHOPTER, 1),
        ]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (BISON_WHISTLE, BISON_SCENARIOS),
    (HEI_BAI, HEI_BAI_SCENARIOS),
    (JET, JET_SCENARIOS),
    (NYLA, NYLA_SCENARIOS),
    (GRASPING_TENTACLES, GRASPING_SCENARIOS),
];
