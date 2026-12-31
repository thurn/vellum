//! Scenarios for a draw counted by different mana values ([CR 202.3]), a search that exiles a
//! card its source's other ability names ([CR 607.2a]), and a target attached to another
//! target ([CR 608.2b]). Also searches of several zones ([CR 701.23a]) and looks that keep
//! or shuffle away what they revealed ([CR 701.24a]).
//!
//! [CR 202.3]: https://yawgatog.com/resources/magic-rules/#R2023
//! [CR 607.2a]: https://yawgatog.com/resources/magic-rules/#R6072a
//! [CR 608.2b]: https://yawgatog.com/resources/magic-rules/#R6082b
//! [CR 701.23a]: https://yawgatog.com/resources/magic-rules/#R70123a
//! [CR 701.24a]: https://yawgatog.com/resources/magic-rules/#R70124a

use vellum_card::{Colors, CounterKind, Subtype, Zone};
use vellum_engine::DecisionKind;
use vellum_scenario::{Action, P0, P1, Permanent, Scenario};
use vellum_scenario_types::{ME, Pick, Resolve, THEM};

use crate::{names, props};

const INSIGHT: &str = names::LUNAR_INSIGHT;
const DRAGON: &str = names::HOARDING_DRAGON;
const ANNIHILATION: &str = names::FIERY_ANNIHILATION;
const BEARS: &str = props::GREEN_CREATURE.card;
const ARTIFACT: &str = props::ARTIFACT.card;
const SCIMITAR: &str = names::LEONIN_SCIMITAR;
const SPLITTER: &str = names::BONESPLITTER;
const MOTHER: &str = names::MOTHER_OF_RUNES;

/// Two creatures of mana value 2 and an Equipment of mana value 1 are two different mana
/// values, and lands are not counted.
const MANA_VALUES: &[Scenario] = &[Scenario::new(
    "Lunar Insight draws a card for each different mana value, not each permanent",
)
.battlefield(
    P0,
    &[
        names::ISLAND,
        names::ISLAND,
        names::ISLAND,
        BEARS,
        BEARS,
        SCIMITAR,
    ],
)
.battlefield(P1, &[names::AIR_ELEMENTAL])
.hand(P0, &[INSIGHT])
.library(P0, &[names::PLAINS; 5])
.actions(&[ME.casts(INSIGHT), Resolve, ME.has_cards(Zone::Hand, 2)])];

/// The artifact card is exiled as the Dragon enters and put into its owner's hand as the
/// Dragon dies.
const EXILED_AND_PUT_BACK: &[Scenario] =
    &[
        Scenario::new("Hoarding Dragon puts the card it exiled into its owner's hand as it dies")
            .interaction(&[names::MURDER])
            .battlefield(
                P0,
                &[
                    names::MOUNTAIN,
                    names::MOUNTAIN,
                    names::MOUNTAIN,
                    names::MOUNTAIN,
                    names::MOUNTAIN,
                    names::SWAMP,
                    names::SWAMP,
                    names::SWAMP,
                ],
            )
            .hand(P0, &[DRAGON, names::MURDER])
            .library(P0, &[ARTIFACT, names::PLAINS, names::PLAINS])
            .actions(&[
                ME.casts(DRAGON),
                Resolve,
                Resolve,
                ME.yes(),
                ME.picks_up_to(ARTIFACT),
                ME.has(Zone::Exile, ARTIFACT, 1),
                ME.casts(names::MURDER),
                Resolve,
                Resolve,
                ME.yes(),
                ME.has(Zone::Hand, ARTIFACT, 1),
                ME.has(Zone::Exile, ARTIFACT, 0),
            ]),
    ];

/// Only the Equipment on the creature can be chosen. It is exiled, and the creature the
/// damage killed is exiled too.
const ATTACHED: &[Scenario] = &[
    Scenario::new(
        "Fiery Annihilation exiles the Equipment on the creature, then the creature that dies",
    )
    .interaction(&[SPLITTER])
    .battlefield(
        P0,
        &[
            names::MOUNTAIN,
            names::MOUNTAIN,
            names::MOUNTAIN,
            names::MOUNTAIN,
            BEARS,
            SCIMITAR,
            SPLITTER,
        ],
    )
    .battlefield(P1, &[names::AIR_ELEMENTAL])
    .hand(P0, &[ANNIHILATION])
    .actions(&[
        // The only creature it can equip, so no choice is asked.
        ME.activates(SCIMITAR, 1),
        Resolve,
        ME.casts(ANNIHILATION),
        ME.targets(BEARS),
        ME.target_count(1),
        Resolve,
        THEM.life(20),
        ME.has(Zone::Exile, SCIMITAR, 1),
        ME.has(Zone::Exile, BEARS, 1),
        ME.controls(SPLITTER, 1),
    ]),
    // The ruling: with an illegal creature target, the Equipment isn't exiled either.
    Scenario::new("Fiery Annihilation leaves the Equipment of a creature that gained protection")
        .interaction(&[MOTHER])
        .battlefield(
            P0,
            &[
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
                MOTHER,
                BEARS,
                SCIMITAR,
            ],
        )
        .hand(P0, &[ANNIHILATION])
        .actions(&[
            ME.activates(SCIMITAR, 1),
            ME.targets(BEARS),
            Resolve,
            ME.casts(ANNIHILATION),
            ME.targets(BEARS),
            ME.target_count(1),
            ME.activates(MOTHER, 0),
            ME.targets(BEARS),
            Resolve,
            ME.chooses_color(Colors::RED),
            Resolve,
            ME.has(Zone::Exile, SCIMITAR, 0),
            ME.controls(SCIMITAR, 1),
            ME.controls(BEARS, 1),
        ]),
];

const GIANT: &str = names::BOONWEAVER_GIANT;
const HYDRA: &str = names::GENESIS_HYDRA;
const NISSA: &str = names::NISSA_WORLDWAKER;
const JACE: &str = names::JACE_THE_LIVING_GUILDPACT;
const PACIFISM: &str = names::PACIFISM;
/// An Aura that enchants a Forest, so never the Giant.
const GROWTH: &str = names::WILD_GROWTH;
const AETHER: &str = names::FROZEN_AETHER;
const PLAINS: &str = names::PLAINS;
const ISLAND: &str = names::ISLAND;
const FOREST: &str = names::FOREST;
const SEVEN_PLAINS: &[&str] = &[PLAINS; 7];
/// Search the graveyard and the hand, not the library.
const NOT_THE_LIBRARY: Action = ME.answers(DecisionKind::Mode, Pick::Number { n: 3 });
/// Search the graveyard, the hand and the library.
const EVERYWHERE: Action = ME.answers(DecisionKind::Mode, Pick::Number { n: 4 });

const SHUFFLE_WOULD_MOVE: &[&str] = &[
    PACIFISM,
    PLAINS,
    ISLAND,
    FOREST,
    names::SWAMP,
    names::MOUNTAIN,
];

/// The Aura must be able to enchant the Giant, and the search still happens, and the library is
/// still shuffled, once the Giant is gone.
const AURA_SEARCHED: &[Scenario] = &[
    Scenario::new("an Aura in the graveyard is put onto the battlefield on Boonweaver Giant")
        .interaction(&[PACIFISM])
        .battlefield(P0, SEVEN_PLAINS)
        .hand(P0, &[GIANT])
        .graveyard(P0, &[PACIFISM])
        .library(P0, &[PLAINS, ISLAND])
        .actions(&[
            ME.casts(GIANT),
            Resolve,
            Resolve,
            ME.yes(),
            NOT_THE_LIBRARY,
            ME.controls(PACIFISM, 1),
            ME.library_top(&[PLAINS, ISLAND]),
        ]),
    // A card in a shared library has no owner, so the move has to name who controls it.
    Scenario::new("an Aura from a shared library is put onto the battlefield on Boonweaver Giant")
        .interaction(&[PACIFISM])
        .battlefield(P0, SEVEN_PLAINS)
        .hand(P0, &[GIANT])
        .shared_library(&[PACIFISM, PLAINS])
        .actions(&[
            ME.casts(GIANT),
            Resolve,
            Resolve,
            ME.yes(),
            EVERYWHERE,
            ME.picks_up_to(PACIFISM),
            ME.controls(PACIFISM, 1),
        ]),
    Scenario::new("an Aura in the library that enchants no creature is not found")
        .interaction(&[GROWTH])
        .battlefield(P0, SEVEN_PLAINS)
        .hand(P0, &[GIANT])
        .library(P0, &[GROWTH, PLAINS])
        .actions(&[
            ME.casts(GIANT),
            Resolve,
            Resolve,
            ME.yes(),
            EVERYWHERE,
            ME.picks_up_to(GROWTH),
            ME.has(Zone::Library, GROWTH, 1),
            ME.controls(GROWTH, 0),
        ]),
    Scenario::new("a library that can't be searched for Boonweaver Giant is not shuffled")
        .interaction(&[names::ASHIOK_DREAM_RENDER, PACIFISM])
        .battlefield(P0, SEVEN_PLAINS)
        .battlefield(P1, &[names::ASHIOK_DREAM_RENDER])
        .hand(P0, &[GIANT])
        .library(P0, SHUFFLE_WOULD_MOVE)
        .actions(&[
            ME.casts(GIANT),
            Resolve,
            Resolve,
            // No choice of zones: the library is not one that can be chosen (see CR 608.2d).
            ME.yes(),
            ME.library_top(SHUFFLE_WOULD_MOVE),
        ]),
    Scenario::new("Boonweaver Giant gone, its search puts nothing onto the battlefield")
        .interaction(&[PACIFISM, names::MURDER])
        .battlefield(P0, SEVEN_PLAINS)
        .battlefield(P1, &[names::SWAMP, names::SWAMP, names::SWAMP])
        .hand(P0, &[GIANT])
        .hand(P1, &[names::MURDER])
        .library(P0, &[PACIFISM, PLAINS])
        .actions(&[
            ME.casts(GIANT),
            Resolve,
            ME.passes(),
            THEM.casts(names::MURDER),
            Resolve,
            Resolve,
            ME.yes(),
            EVERYWHERE,
            ME.picks_up_to(PACIFISM),
            ME.has(Zone::Library, PACIFISM, 1),
            ME.controls(PACIFISM, 0),
        ]),
];

const FIVE_FORESTS: &[&str] = &[FOREST; 5];

/// The cards revealed are as many as the announced X, or the whole of a shorter library.
const REVEALED_BY_THE_HYDRA: &[Scenario] = &[
    Scenario::new("Genesis Hydra puts a permanent card from a short library onto the battlefield")
        .battlefield(P0, FIVE_FORESTS)
        .hand(P0, &[HYDRA])
        .library(P0, &[FOREST, BEARS])
        .actions(&[
            ME.casts(HYDRA),
            ME.x(3),
            Resolve,
            ME.yes(),
            ME.controls(BEARS, 1),
            Resolve,
            ME.pt(HYDRA, 3, 3),
            ME.has(Zone::Library, FOREST, 1),
        ]),
    Scenario::new("Genesis Hydra takes no land and no card above X")
        .interaction(&[names::AIR_ELEMENTAL])
        .battlefield(P0, FIVE_FORESTS)
        .hand(P0, &[HYDRA])
        .library(P0, &[FOREST, names::AIR_ELEMENTAL])
        .actions(&[
            ME.casts(HYDRA),
            ME.x(3),
            Resolve,
            ME.has(Zone::Library, FOREST, 1),
            ME.has(Zone::Library, names::AIR_ELEMENTAL, 1),
            Resolve,
            ME.pt(HYDRA, 3, 3),
        ]),
    Scenario::new("an Aura revealed by Genesis Hydra can't enchant the Hydra still being cast")
        .interaction(&[PACIFISM])
        .battlefield(P0, FIVE_FORESTS)
        .hand(P0, &[HYDRA])
        .library(P0, &[PACIFISM, FOREST])
        .actions(&[
            ME.casts(HYDRA),
            ME.x(2),
            Resolve,
            ME.yes(),
            ME.has(Zone::Library, PACIFISM, 1),
            ME.controls(PACIFISM, 0),
        ]),
    Scenario::new("Genesis Hydra cast with X 0 reveals nothing and dies")
        .battlefield(P0, FIVE_FORESTS)
        .hand(P0, &[HYDRA])
        .library(P0, &[BEARS])
        .actions(&[
            ME.casts(HYDRA),
            ME.x(0),
            Resolve,
            ME.has(Zone::Library, BEARS, 1),
            Resolve,
            ME.has(Zone::Graveyard, HYDRA, 1),
        ]),
];

const NISSA_READY: &[Permanent] = &[Permanent::new(NISSA).counters(CounterKind::Loyalty, 7)];

/// Only the lands the search found become creatures, and they stay lands.
const LANDS_AWOKEN: &[Scenario] = &[
    Scenario::new("Nissa, Worldwaker animates the basic lands her search found and no others")
        .permanents(P0, NISSA_READY)
        .battlefield(P0, &[PLAINS])
        .library(P0, &[FOREST, BEARS, ISLAND])
        .actions(&[
            ME.activates(NISSA, 2),
            Resolve,
            ME.picks_up_to(FOREST),
            ME.picks_up_to(ISLAND),
            ME.pt(FOREST, 4, 4),
            ME.pt(ISLAND, 4, 4),
            ME.has_subtype(FOREST, Subtype::Elemental, true),
            ME.has_subtype(FOREST, Subtype::Forest, true),
            ME.creature(PLAINS, false),
            ME.has(Zone::Library, BEARS, 1),
        ]),
    Scenario::new("Nissa, Worldwaker finds no land in a library without a basic one")
        .permanents(P0, NISSA_READY)
        .battlefield(P0, &[PLAINS])
        .library(P0, &[BEARS])
        .actions(&[
            ME.activates(NISSA, 2),
            Resolve,
            ME.creature(PLAINS, false),
            ME.has(Zone::Library, BEARS, 1),
        ]),
    Scenario::new("a land that enters tapped still becomes a creature for Nissa, Worldwaker")
        .interaction(&[AETHER])
        .permanents(P0, NISSA_READY)
        .battlefield(P1, &[AETHER])
        .library(P0, &[FOREST])
        .actions(&[
            ME.activates(NISSA, 2),
            Resolve,
            ME.picks_up_to(FOREST),
            ME.tapped(FOREST, 1),
            ME.pt(FOREST, 4, 4),
        ]),
    Scenario::new("Nissa, Worldwaker makes a land a creature that is still a land")
        .battlefield(P0, &[NISSA, PLAINS])
        .library(P0, &[FOREST])
        .actions(&[
            ME.activates(NISSA, 0),
            Resolve,
            ME.pt(PLAINS, 4, 4),
            ME.has_loyalty(NISSA, 4),
        ]),
];

const JACE_READY: &[Permanent] = &[Permanent::new(JACE).counters(CounterKind::Loyalty, 8)];

const JACE_LOOKS: &[Scenario] = &[
    Scenario::new("Jace, the Living Guildpact puts one of the top two cards into the graveyard")
        .battlefield(P0, &[JACE])
        .library(P0, &[PLAINS, ISLAND, FOREST])
        .actions(&[
            ME.activates(JACE, 0),
            Resolve,
            ME.picks(ISLAND),
            ME.has(Zone::Graveyard, ISLAND, 1),
            ME.library_top(&[PLAINS, FOREST]),
        ]),
    Scenario::new("Jace, the Living Guildpact looks at an empty library and nothing moves")
        .battlefield(P0, &[JACE])
        .library(P0, &[])
        .actions(&[
            ME.activates(JACE, 0),
            Resolve,
            ME.has_cards(Zone::Graveyard, 0),
            ME.has_loyalty(JACE, 6),
        ]),
    Scenario::new("Jace, the Living Guildpact shuffles every hand and graveyard away")
        .permanents(P0, JACE_READY)
        .hand(P0, &[ISLAND])
        .hand(P1, &[PLAINS])
        .graveyard(P1, &[FOREST])
        .library(P0, &[PLAINS; 8])
        .library(P1, &[ISLAND; 3])
        .actions(&[
            ME.activates(JACE, 2),
            Resolve,
            ME.has_cards(Zone::Hand, 7),
            THEM.has_cards(Zone::Hand, 0),
            THEM.has_cards(Zone::Graveyard, 0),
        ]),
    Scenario::new("Jace, the Living Guildpact shuffles the one graveyard of a shared deck")
        .shared()
        .permanents(P0, JACE_READY)
        .hand(P0, &[ISLAND])
        .hand(P1, &[PLAINS])
        .shared_graveyard(&[FOREST])
        .shared_library(&[PLAINS; 8])
        .actions(&[
            ME.activates(JACE, 2),
            Resolve,
            ME.has_cards(Zone::Hand, 7),
            THEM.has_cards(Zone::Hand, 0),
            ME.has_cards(Zone::Graveyard, 0),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (INSIGHT, MANA_VALUES),
    (DRAGON, EXILED_AND_PUT_BACK),
    (ANNIHILATION, ATTACHED),
    (GIANT, AURA_SEARCHED),
    (HYDRA, REVEALED_BY_THE_HYDRA),
    (NISSA, LANDS_AWOKEN),
    (JACE, JACE_LOOKS),
];
