//! Auras and Equipment put onto, or moved to, one permanent after another: a card offered for
//! each of several new tokens, an Equipment revealed for an exerted creature, Roles for a
//! creature that entered, and attachments gathered onto one creature.

use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, Pick, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::names;

const LIVESTOCK: &str = names::LIBERATED_LIVESTOCK;
const GYLWAIN: &str = names::GYLWAIN_CASTING_DIRECTOR;
const BALAN: &str = names::BALAN_WANDERING_KNIGHT;
const BLADEMASTER: &str = names::HEAVENLY_BLADEMASTER;
const PAN: &str = names::FIELD_TESTED_FRYING_PAN;
const CHARGERS: &str = names::ROHIRRIM_CHARGERS;
const OUPHE: &str = names::KNICKKNACK_OUPHE;
const PACIFISM: &str = names::PACIFISM;
const RANCOR: &str = names::RANCOR;
const WILD_GROWTH: &str = names::WILD_GROWTH;
const SPLITTER: &str = names::BONESPLITTER;
const SCIMITAR: &str = names::LEONIN_SCIMITAR;
const MURDER: &str = names::MURDER;
const RAGE: &str = names::MONSTROUS_RAGE;
const BEARS: &str = names::GRIZZLY_BEARS;
const PLAINS: &str = names::PLAINS;
const SWAMP: &str = names::SWAMP;
const FOREST: &str = names::FOREST;
const MOUNTAIN: &str = names::MOUNTAIN;
const ISLAND: &str = names::ISLAND;

/// Liberated Livestock dies with two Auras that could go on a token and one that could not.
const fn livestock(name: &'static str) -> Scenario {
    Scenario::new(name)
        .interaction(&[MURDER, PACIFISM, RANCOR, WILD_GROWTH])
        .hand(P0, &[MURDER, PACIFISM, WILD_GROWTH])
        .graveyard(P0, &[RANCOR])
        .battlefield(P0, &[LIVESTOCK, SWAMP, SWAMP, SWAMP])
        .battlefield(P1, &[BEARS])
}

/// The tokens are offered a card one after another, and a card is used once. Wild Growth,
/// which enchants only a land, is never offered.
const EACH_TOKEN: &[Action] = &[
    ME.casts(MURDER),
    ME.targets(LIVESTOCK),
    Resolve,
    Resolve,
    ME.picks_up_to(PACIFISM),
    ME.picks_up_to(RANCOR),
    ME.controls("Cat Token", 1),
    ME.controls("Bird Token", 1),
    ME.controls("Ox Token", 1),
    ME.controls(PACIFISM, 1),
    ME.controls(RANCOR, 1),
    ME.has(Zone::Hand, WILD_GROWTH, 1),
];

const LIVESTOCK_SCENARIOS: &[Scenario] = &[
    livestock("Liberated Livestock puts an Aura from hand and one from graveyard on its tokens")
        .actions(EACH_TOKEN),
    livestock("Liberated Livestock's tokens get Auras at a table of three")
        .seats(3)
        .actions(EACH_TOKEN),
    livestock("Liberated Livestock may skip a token and use the Aura on a later one").actions(&[
        ME.casts(MURDER),
        ME.targets(LIVESTOCK),
        Resolve,
        Resolve,
        ME.done_picking(),
        ME.picks_up_to(RANCOR),
        ME.done_picking(),
        ME.controls(RANCOR, 1),
        ME.has(Zone::Hand, PACIFISM, 1),
    ]),
];

const GYLWAIN_SCENARIOS: &[Scenario] =
    &[
        Scenario::new("Gylwain's Royal Role stays beside another player's Role")
            .interaction(&[RAGE])
            .hand(P0, &[BEARS])
            .battlefield(P0, &[GYLWAIN, FOREST, FOREST])
            .hand(P1, &[RAGE])
            .battlefield(P1, &[MOUNTAIN])
            .actions(&[
                ME.casts(BEARS),
                Resolve,
                ME.answers(DecisionKind::Mode, Pick::Number { n: 0 }),
                THEM.casts(RAGE),
                THEM.targets(BEARS),
                Resolve,
                ME.pt(BEARS, 6, 4),
                ME.controls("Royal", 1),
                THEM.controls("Monster", 1),
            ]),
    ];

const BALAN_SCENARIOS: &[Scenario] =
    &[
        Scenario::new("Balan gathers the Equipment that isn't on it yet and gains double strike")
            .interaction(&[SPLITTER])
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    BALAN, BEARS, SPLITTER, SPLITTER, PLAINS, PLAINS, PLAINS, PLAINS,
                ],
            )
            .actions(&[
                ME.activates(SPLITTER, 1),
                ME.targets(BALAN),
                Resolve,
                ME.pt(BALAN, 5, 3),
                ME.activates(BALAN, 1),
                Resolve,
                ME.pt(BALAN, 7, 3),
                ME.pt(BEARS, 2, 2),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(BALAN),
                ME.done_attacking(),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(6),
            ]),
    ];

const BLADEMASTER_SCENARIOS: &[Scenario] =
    &[
        Scenario::new("Heavenly Blademaster counts only what is attached to it")
            .interaction(&[SPLITTER])
            .hand(P0, &[BLADEMASTER])
            .battlefield(
                P0,
                &[
                    BEARS, SPLITTER, SCIMITAR, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS,
                ],
            )
            .actions(&[
                ME.casts(BLADEMASTER),
                Resolve,
                Resolve,
                ME.yes(),
                ME.picks_up_to(SPLITTER),
                ME.done_picking(),
                ME.pt(BLADEMASTER, 5, 6),
                ME.pt(BEARS, 3, 3),
            ]),
    ];

const PAN_SCENARIOS: &[Scenario] = &[Scenario::new(
    "Field-Tested Frying Pan arms its Halfling, which grows as its player gains life",
)
.hand(P0, &[PAN])
.battlefield(P0, &[PLAINS, PLAINS, PLAINS, PLAINS, PLAINS])
.actions(&[
    ME.casts(PAN),
    Resolve,
    Resolve,
    ME.controls("Food Token", 1),
    ME.token_pt("Halfling Token", 1, 1),
    ME.activates("Food Token", 0),
    Resolve,
    Resolve,
    ME.life(23),
    ME.token_pt("Halfling Token", 4, 4),
])];

const SHARED_SCENARIOS: &[Scenario] =
    &[
        Scenario::new("Liberated Livestock takes an Aura from the graveyard both players share")
            .shared()
            .interaction(&[MURDER, RANCOR])
            .hand(P0, &[MURDER])
            .shared_graveyard(&[RANCOR])
            .battlefield(P0, &[LIVESTOCK, SWAMP, SWAMP, SWAMP])
            .actions(&[
                ME.casts(MURDER),
                Resolve,
                Resolve,
                ME.picks_up_to(RANCOR),
                ME.controls(RANCOR, 1),
            ]),
    ];

const CHARGERS_SCENARIOS: &[Scenario] = &[
    Scenario::new("Rohirrim Chargers reveals down to an Equipment and attaches it as it attacks")
        .at(1, P0, TurnStep::PrecombatMain)
        .interaction(&[SPLITTER])
        .battlefield(P0, &[CHARGERS])
        .library(P0, &[ISLAND, SPLITTER, ISLAND])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(CHARGERS),
            ME.yes(),
            stack(1),
            Resolve,
            ME.controls(SPLITTER, 1),
            ME.pt(CHARGERS, 6, 4),
        ]),
    Scenario::new("An exerted creature that left leaves the revealed Equipment unattached")
        .at(1, P0, TurnStep::PrecombatMain)
        .interaction(&[SPLITTER, MURDER])
        .battlefield(P0, &[CHARGERS, BEARS])
        .library(P0, &[SPLITTER, ISLAND])
        .hand(P1, &[MURDER])
        .battlefield(P1, &[SWAMP, SWAMP, SWAMP])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            THEM.passes(),
            ME.attacks_with(CHARGERS),
            ME.done_attacking(),
            ME.yes(),
            THEM.casts(MURDER),
            THEM.targets(CHARGERS),
            Resolve,
            ME.controls(SPLITTER, 1),
            ME.pt(BEARS, 2, 2),
        ]),
];

const OUPHE_SCENARIOS: &[Scenario] =
    &[
        Scenario::new(
            "Knickknack Ouphe puts the revealed Auras it can afford onto the battlefield",
        )
        .interaction(&[PACIFISM])
        .hand(P0, &[OUPHE])
        .battlefield(P0, &[FOREST, FOREST, FOREST])
        .battlefield(P1, &[BEARS])
        .library(P0, &[PACIFISM, ISLAND, ISLAND])
        .actions(&[
            ME.casts(OUPHE),
            ME.x(2),
            Resolve,
            Resolve,
            ME.picks_up_to(PACIFISM),
            ME.picks(BEARS),
            ME.controls(PACIFISM, 1),
            ME.pt(OUPHE, 3, 3),
        ]),
    ];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (LIVESTOCK, LIVESTOCK_SCENARIOS),
    (LIVESTOCK, SHARED_SCENARIOS),
    (GYLWAIN, GYLWAIN_SCENARIOS),
    (BALAN, BALAN_SCENARIOS),
    (BLADEMASTER, BLADEMASTER_SCENARIOS),
    (PAN, PAN_SCENARIOS),
    (CHARGERS, CHARGERS_SCENARIOS),
    (OUPHE, OUPHE_SCENARIOS),
];
