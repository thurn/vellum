//! "Reveal the top X cards of your library, put all [kind] cards from among them into your
//! hand": every card revealed is public
//! ([CR 701.20a](https://yawgatog.com/resources/magic-rules/#R70120a)): "To reveal a card, show
//! that card to all players for a brief time." Every match moves, with nothing to choose, and
//! the number revealed counts the cards, whether or not they match.

use vellum_engine::Zone;
use vellum_scenario::{P0, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM};

use crate::names;

const DEPALA: &str = names::DEPALA_PILOT_EXEMPLAR;
const EXPERIMENT: &str = names::MADCAP_EXPERIMENT;
const COPTER: &str = names::SMUGGLERS_COPTER;
const NEXUS: &str = names::MASKWOOD_NEXUS;
const DWARF: &str = names::TOOLCRAFT_EXEMPLAR;
const THOPTER: &str = names::ORNITHOPTER;
const MESSENGER: &str = names::SYLVAN_MESSENGER;
const ELF: &str = names::LLANOWAR_ELVES;
const NONCREATURE_ELF: &str = names::PROWESS_OF_THE_FAIR;

const FOUR_FORESTS: &[&str] = &[names::FOREST, names::FOREST, names::FOREST, names::FOREST];

const FOUR_MOUNTAINS: &[&str] = &[
    DEPALA,
    names::MOUNTAIN,
    names::MOUNTAIN,
    names::MOUNTAIN,
    names::MOUNTAIN,
];

/// Depala attacks and pays for X cards: each Dwarf and Vehicle goes to hand and the rest stay.
pub const DEPALA_SCENARIOS: &[Scenario] = &[
    Scenario::new("Depala puts every Dwarf and Vehicle card revealed into hand")
        .interaction(&[DWARF, COPTER, names::GEARSHIFT_ACE])
        .battlefield(P0, FOUR_MOUNTAINS)
        .library(
            P0,
            &[
                DWARF,
                names::ISLAND,
                COPTER,
                names::GEARSHIFT_ACE,
                names::PLAINS,
            ],
        )
        .actions(&[
            ME.attacks_with(DEPALA),
            Resolve,
            ME.yes(),
            ME.x(4),
            ME.has(Zone::Hand, DWARF, 1),
            ME.has(Zone::Hand, COPTER, 1),
            ME.has(Zone::Hand, names::GEARSHIFT_ACE, 1),
            ME.has_cards(Zone::Hand, 3),
            ME.has_cards(Zone::Library, 2),
        ]),
    Scenario::new("Depala reveals nothing when X is zero")
        .interaction(&[DWARF])
        .battlefield(P0, FOUR_MOUNTAINS)
        .library(P0, &[DWARF, names::ISLAND])
        .actions(&[
            ME.attacks_with(DEPALA),
            Resolve,
            ME.yes(),
            ME.x(0),
            ME.has_cards(Zone::Hand, 0),
            ME.has_cards(Zone::Library, 2),
        ]),
    Scenario::new("Depala's controller may decline to pay")
        .interaction(&[DWARF])
        .battlefield(P0, FOUR_MOUNTAINS)
        .library(P0, &[DWARF, names::ISLAND])
        .actions(&[
            ME.attacks_with(DEPALA),
            Resolve,
            ME.no(),
            ME.has_cards(Zone::Hand, 0),
            ME.has_cards(Zone::Library, 2),
        ]),
    Scenario::new("An uncrewed Vehicle gets no bonus from Depala and a Dwarf Vehicle gets both")
        .interaction(&[COPTER, NEXUS])
        .battlefield(P0, &[DEPALA, COPTER, NEXUS])
        .library(P0, &[names::ISLAND])
        .actions(&[
            ME.creature(COPTER, false),
            // Crewing taps Depala, so their trigger resolves before the crew ability.
            ME.activates(COPTER, 2),
            Resolve,
            ME.no(),
            Resolve,
            ME.pt(COPTER, 5, 5),
        ]),
];

/// Madcap Experiment deals damage for every card revealed, the artifact included.
pub const EXPERIMENT_SCENARIOS: &[Scenario] = &[
    Scenario::new("Madcap Experiment counts the artifact among the cards revealed")
        .battlefield(P0, FOUR_MOUNTAINS_ONLY)
        .hand(P0, &[EXPERIMENT])
        .library(P0, &[names::ISLAND, names::PLAINS, THOPTER, names::FOREST])
        .actions(&[
            ME.casts(EXPERIMENT),
            Resolve,
            ME.has(Zone::Battlefield, THOPTER, 1),
            ME.has_cards(Zone::Library, 3),
            ME.life(17),
            THEM.life(20),
        ]),
    Scenario::new("Madcap Experiment counts every card when there is no artifact")
        .battlefield(P0, FOUR_MOUNTAINS_ONLY)
        .hand(P0, &[EXPERIMENT])
        .library(P0, &[names::ISLAND, names::PLAINS])
        .actions(&[
            ME.casts(EXPERIMENT),
            Resolve,
            ME.has_cards(Zone::Library, 2),
            ME.life(18),
        ]),
    Scenario::new("Madcap Experiment deals no damage with an empty library")
        .battlefield(P0, FOUR_MOUNTAINS_ONLY)
        .hand(P0, &[EXPERIMENT])
        .library(P0, &[])
        .actions(&[ME.casts(EXPERIMENT), Resolve, ME.life(20)]),
    Scenario::new("Madcap Experiment deals one damage with a library of one artifact")
        .battlefield(P0, FOUR_MOUNTAINS_ONLY)
        .hand(P0, &[EXPERIMENT])
        .library(P0, &[THOPTER])
        .actions(&[
            ME.casts(EXPERIMENT),
            Resolve,
            ME.has(Zone::Battlefield, THOPTER, 1),
            ME.has_cards(Zone::Library, 0),
            ME.life(19),
        ]),
];

const FOUR_MOUNTAINS_ONLY: &[&str] = &[
    names::MOUNTAIN,
    names::MOUNTAIN,
    names::MOUNTAIN,
    names::MOUNTAIN,
];

/// Sylvan Messenger takes every Elf card among the four without asking, whatever its card type.
/// The cards that stay are put on the bottom in an order chosen only when they differ.
pub const MESSENGER_SCENARIOS: &[Scenario] = &[
    Scenario::new("Sylvan Messenger takes a noncreature Elf with the other Elf")
        .interaction(&[ELF, NONCREATURE_ELF])
        .battlefield(P0, FOUR_FORESTS)
        .hand(P0, &[MESSENGER])
        .library(
            P0,
            &[
                ELF,
                names::PLAINS,
                NONCREATURE_ELF,
                names::ISLAND,
                names::MOUNTAIN,
            ],
        )
        .actions(&[
            ME.casts(MESSENGER),
            Resolve,
            Resolve,
            // The two cards left differ, so their owner orders them.
            ME.picks(names::ISLAND),
            ME.has(Zone::Hand, ELF, 1),
            ME.has(Zone::Hand, NONCREATURE_ELF, 1),
            ME.has_cards(Zone::Hand, 2),
            ME.library_top(&[names::MOUNTAIN, names::ISLAND, names::PLAINS]),
        ]),
    Scenario::new("Sylvan Messenger takes nothing when it reveals no Elf")
        .interaction(&[ELF])
        .battlefield(P0, FOUR_FORESTS)
        .hand(P0, &[MESSENGER])
        .library(
            P0,
            &[
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                ELF,
            ],
        )
        .actions(&[
            ME.casts(MESSENGER),
            Resolve,
            Resolve,
            ME.has_cards(Zone::Hand, 0),
            ME.has_cards(Zone::Library, 5),
            ME.library_top(&[ELF]),
        ]),
    Scenario::new("Sylvan Messenger reveals a library of fewer than four cards")
        .interaction(&[ELF])
        .battlefield(P0, FOUR_FORESTS)
        .hand(P0, &[MESSENGER])
        .library(P0, &[names::PLAINS, ELF])
        .actions(&[
            ME.casts(MESSENGER),
            Resolve,
            Resolve,
            ME.has(Zone::Hand, ELF, 1),
            ME.has_cards(Zone::Hand, 1),
            ME.has_cards(Zone::Library, 1),
        ]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (DEPALA, DEPALA_SCENARIOS),
    (EXPERIMENT, EXPERIMENT_SCENARIOS),
    (MESSENGER, MESSENGER_SCENARIOS),
];
