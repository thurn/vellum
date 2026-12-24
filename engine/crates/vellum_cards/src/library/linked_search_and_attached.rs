//! Scenarios for a draw counted by different mana values ([CR 202.3]), a search that exiles a
//! card its source's other ability names ([CR 607.2a]), and a target attached to another
//! target ([CR 608.2b]).
//!
//! [CR 202.3]: https://yawgatog.com/resources/magic-rules/#R2023
//! [CR 607.2a]: https://yawgatog.com/resources/magic-rules/#R6072a
//! [CR 608.2b]: https://yawgatog.com/resources/magic-rules/#R6082b

use vellum_card::{Colors, Zone};
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM};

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

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (INSIGHT, MANA_VALUES),
    (DRAGON, EXILED_AND_PUT_BACK),
    (ANNIHILATION, ATTACHED),
];
