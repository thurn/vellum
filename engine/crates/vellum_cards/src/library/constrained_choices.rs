//! Choices restricted by earlier picks and choices made by another player.

use vellum_card::{Castings, FaceIx};
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to};

use crate::{names, props, tokens};

const JOURNEY: &str = names::AANGS_JOURNEY;
const SHRINE: &str = names::HONDEN_OF_SEEING_WINDS;
const TEACHINGS: &str = names::ELEMENTAL_TEACHINGS;
const MERCHANT: &str = names::UNLUCKY_CABBAGE_MERCHANT;
const CONFRONTATION: &str = names::DESTINED_CONFRONTATION;
const ATTACKER: &str = names::COMBUSTION_MAN;
const SMALL: &str = props::VANILLA.card;
const LARGE: &str = props::FLIER.card;
const LAND: &str = names::FOREST;

const PAIR: &[Scenario] = &[
    Scenario::new("A kicked search finds a Shrine first and a basic land second")
        .interaction(&[SHRINE])
        .hand(P0, &[JOURNEY])
        .battlefield(P0, &[LAND; 4])
        .library(P0, &[SHRINE, SHRINE, LAND])
        .actions(&[
            Action::Cast {
                player: P0,
                card: JOURNEY,
                face: FaceIx::FRONT,
                costs: Castings::only(0),
            },
            Resolve,
            ME.picks_up_to(SHRINE),
            ME.deciding(DecisionKind::ChooseUpTo, 2),
            ME.picks_up_to(LAND),
            ME.has(Zone::Hand, SHRINE, 1),
            ME.has(Zone::Hand, LAND, 1),
            ME.life(22),
        ]),
    Scenario::new("The ordinary search finds just a basic land")
        .hand(P0, &[JOURNEY])
        .battlefield(P0, &[LAND; 2])
        .library(P0, &[names::ISLAND])
        .actions(&[
            ME.casts(JOURNEY),
            Resolve,
            ME.picks_up_to(names::ISLAND),
            ME.has(Zone::Hand, names::ISLAND, 1),
            ME.life(22),
        ]),
];

const DIFFERENT: &[Scenario] = &[Scenario::new(
    "The next land must have a different name and the opponent chooses two for the graveyard",
)
.hand(P0, &[TEACHINGS])
.battlefield(P0, &[LAND; 5])
.library(
    P0,
    &[
        names::PLAINS,
        names::PLAINS,
        names::MOUNTAIN,
        names::SWAMP,
        names::ISLAND,
    ],
)
.actions(&[
    ME.casts(TEACHINGS),
    Resolve,
    ME.picks_up_to(names::PLAINS),
    ME.deciding(DecisionKind::ChooseUpTo, 4),
    ME.picks_up_to(names::ISLAND),
    ME.picks_up_to(names::MOUNTAIN),
    ME.picks_up_to(names::SWAMP),
    THEM.picks(names::SWAMP),
    THEM.picks(names::PLAINS),
    ME.has(Zone::Graveyard, names::SWAMP, 1),
    ME.has(Zone::Graveyard, names::PLAINS, 1),
    ME.tapped(names::ISLAND, 1),
    ME.tapped(names::MOUNTAIN, 1),
    ME.has(Zone::Library, names::PLAINS, 1),
])];

const BOTTOM: &[Scenario] = &[
    Scenario::new("Searching for a land returns the creature before the shuffle")
        .hand(P0, &[MERCHANT])
        .battlefield(P0, &[LAND; 4])
        .library(P0, &[names::ISLAND])
        .actions(&[
            ME.casts(MERCHANT),
            Resolve,
            Resolve,
            ME.activates(tokens::FOOD_TOKEN, 0),
            Resolve,
            ME.yes(),
            ME.picks_up_to(names::ISLAND),
            ME.tapped(names::ISLAND, 1),
            ME.has(Zone::Library, MERCHANT, 1),
            Resolve,
            ME.life(23),
        ]),
    Scenario::new("Searching without finding still returns the creature")
        .hand(P0, &[MERCHANT])
        .battlefield(P0, &[LAND; 4])
        .library(P0, &[names::ISLAND])
        .actions(&[
            ME.casts(MERCHANT),
            Resolve,
            Resolve,
            ME.activates(tokens::FOOD_TOKEN, 0),
            Resolve,
            ME.yes(),
            ME.done_picking(),
            ME.has(Zone::Library, MERCHANT, 1),
            ME.has(Zone::Library, names::ISLAND, 1),
            Resolve,
            ME.life(23),
        ]),
];

const POWER: &[Scenario] =
    &[
        Scenario::new("Each player chooses what to keep before either player sacrifices")
            .hand(P0, &[CONFRONTATION])
            .battlefield(
                P0,
                &[
                    names::PLAINS,
                    names::PLAINS,
                    names::PLAINS,
                    names::PLAINS,
                    SMALL,
                    SMALL,
                    LARGE,
                ],
            )
            .battlefield(P1, &[SMALL, LARGE])
            .actions(&[
                ME.casts(CONFRONTATION),
                Resolve,
                ME.picks_up_to(SMALL),
                ME.deciding(DecisionKind::ChooseUpTo, 2),
                ME.picks_up_to(SMALL),
                THEM.deciding(DecisionKind::ChooseUpTo, 3),
                ME.controls(LARGE, 1),
                THEM.picks_up_to(LARGE),
                ME.controls(SMALL, 2),
                ME.has(Zone::Graveyard, LARGE, 1),
                THEM.controls(LARGE, 1),
                THEM.has(Zone::Graveyard, SMALL, 1),
            ]),
    ];

const UNLESS: &[Scenario] = &[
    Scenario::new("The target's controller accepts the attacker's damage to keep the permanent")
        .battlefield(P0, &[ATTACKER])
        .battlefield(P1, &[LAND])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(ATTACKER),
            ME.targets(LAND),
            Resolve,
            THEM.yes(),
            advance_to(1, TurnStep::PostcombatMain),
            // The defending player took both the ability's damage and combat damage.
            THEM.life(12),
            THEM.controls(LAND, 1),
        ]),
    Scenario::new("The target's controller declines damage and loses the permanent")
        .battlefield(P0, &[ATTACKER])
        .battlefield(P1, &[LAND])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(ATTACKER),
            ME.targets(LAND),
            Resolve,
            THEM.no(),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(16),
            THEM.has(Zone::Graveyard, LAND, 1),
        ]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (JOURNEY, PAIR),
    (TEACHINGS, DIFFERENT),
    (MERCHANT, BOTTOM),
    (CONFRONTATION, POWER),
    (ATTACKER, UNLESS),
];
