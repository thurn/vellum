//! Creature types and colors shared with a permanent (see [CR 205.3m]), the creature with the
//! least power, nonbasic landwalk ([CR 702.14c]) and protection from each of a creature's colors
//! ([CR 702.16i]).
//!
//! [CR 205.3m]: https://yawgatog.com/resources/magic-rules/#R2053m
//! [CR 702.14c]: https://yawgatog.com/resources/magic-rules/#R70214c
//! [CR 702.16i]: https://yawgatog.com/resources/magic-rules/#R70216i

use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, Pick, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const RADAGAST: &str = names::RADAGAST_THE_BROWN;
const WIZARD: &str = names::PRODIGAL_SORCERER;
const RINGSIGHT: &str = names::RINGSIGHT;
const LEGEND: &str = names::ISAMARU_HOUND_OF_KONDA;
const WHITE: &str = names::SAVANNAH_LIONS;
const BEARS: &str = names::GRIZZLY_BEARS;
const RELIC: &str = props::COLORLESS_CREATURE.card;
const WITCH_KING: &str = names::WITCH_KING_BRINGER_OF_RUIN;
const BOOTS: &str = names::TRAILBLAZERS_BOOTS;
const FROG: &str = names::TURN_TO_FROG;
const NONBASIC: &str = names::TUNDRA;
const EOWYN: &str = names::EOWYN_FEARLESS_KNIGHT;
const ANGEL: &str = names::SERRA_ANGEL;
const GROUND: &str = props::GREEN_CREATURE.card;
const FOREST: &str = names::FOREST;
const ISLAND: &str = names::ISLAND;
const PLAINS: &str = names::PLAINS;
const MOUNTAIN: &str = names::MOUNTAIN;

/// "A creature card that doesn't share a creature type with a creature you control": Radagast
/// is a Wizard, so of a Wizard and a Bear only the Bear may be revealed.
pub const UNSHARED_TYPE: &[Scenario] = &[Scenario::new(
    "Radagast offers no card that shares a creature type with his controller's creatures",
)
.interaction(&[WIZARD])
.battlefield(P0, &[FOREST, FOREST, FOREST, FOREST])
.hand(P0, &[RADAGAST])
.library(P0, &[WIZARD, BEARS, FOREST, ISLAND])
.actions(&[
    ME.casts(RADAGAST),
    Resolve,
    stack(1),
    Resolve,
    // One card may be taken, so "you may reveal" is a yes or no.
    ME.deciding(DecisionKind::YesNo, 2),
    ME.yes(),
    ME.has(Zone::Hand, BEARS, 1),
    ME.has(Zone::Library, WIZARD, 1),
])];

/// "A card that shares a color with a legendary creature you control": with a white legend,
/// neither a green card nor a colorless one.
pub const SHARED_COLOR: &[Scenario] =
    &[
        Scenario::new("Ringsight finds only a card that shares a color with a legendary creature")
            .interaction(&[LEGEND])
            .battlefield(P0, &[LEGEND, ISLAND, names::SWAMP, ISLAND])
            .hand(P0, &[RINGSIGHT])
            .library(P0, &[BEARS, WHITE, RELIC])
            .actions(&[
                ME.casts(RINGSIGHT),
                Resolve,
                // Done and the Lions.
                ME.deciding(DecisionKind::ChooseUpTo, 2),
                ME.picks_up_to(WHITE),
                ME.has(Zone::Hand, WHITE, 1),
                ME.ring_bearer(Some(LEGEND)),
            ]),
    ];

/// "Defending player sacrifices a creature with the least power among creatures they control."
pub const LEAST_POWER: &[Scenario] =
    &[
        Scenario::new("Witch-king's attack takes the defending player's weakest creature")
            .battlefield(P0, &[WITCH_KING])
            .battlefield(P1, &[ANGEL, BEARS, WHITE])
            .hand(P0, &[PLAINS])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(WITCH_KING),
                stack(1),
                Resolve,
                // The Bears and the Lions both have power 2, so their controller chooses.
                THEM.picks(WHITE),
                THEM.has(Zone::Graveyard, WHITE, 1),
                THEM.controls(BEARS, 1),
                THEM.controls(ANGEL, 1),
            ]),
    ];

/// "Equipped creature has nonbasic landwalk": it can't be blocked by a player with a nonbasic
/// land, and can by one with basic lands alone.
pub const NONBASIC_LANDWALK: &[Scenario] = &[
    Scenario::new("nonbasic landwalk evades a player who controls a nonbasic land")
        .battlefield(P0, &[GROUND, BOOTS, PLAINS, PLAINS])
        .battlefield(P1, &[BEARS, NONBASIC])
        .actions(&[
            ME.activates(BOOTS, 1),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(GROUND),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.controls(BEARS, 1),
            ME.controls(GROUND, 1),
        ]),
    Scenario::new("nonbasic landwalk does nothing against basic lands")
        .battlefield(P0, &[GROUND, BOOTS, PLAINS, PLAINS])
        .battlefield(P1, &[BEARS, ISLAND])
        .actions(&[
            ME.activates(BOOTS, 1),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(GROUND),
            // To block it, or not to block.
            THEM.deciding(DecisionKind::Blocker, 2),
            THEM.answers(DecisionKind::Blocker, Pick::Done),
            advance_to(1, TurnStep::PostcombatMain),
        ]),
    Scenario::new("nonbasic landwalk is lost with the creature's other abilities")
        .interaction(&[FROG])
        .battlefield(P0, &[GROUND, BOOTS, PLAINS, PLAINS])
        .battlefield(P1, &[BEARS, NONBASIC, ISLAND])
        .hand(P1, &[FROG])
        .actions(&[
            ME.activates(BOOTS, 1),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            THEM.passes(),
            ME.attacks_with(GROUND),
            THEM.casts(FROG),
            THEM.targets(GROUND),
            THEM.chooses(DecisionKind::Blocker, BEARS),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(20),
        ]),
];

/// "Protection from each of that creature's colors", read of the creature as it last was on
/// the battlefield: the exiled Angel was white, so a white creature can't block Éowyn.
pub const COLORS_OF_EXILED: &[Scenario] =
    &[
        Scenario::new("Éowyn can't be blocked by a creature of the exiled creature's color")
            .interaction(&[ANGEL, WHITE])
            .battlefield(P0, &[PLAINS, PLAINS, MOUNTAIN, MOUNTAIN])
            .battlefield(P1, &[ANGEL, WHITE])
            .hand(P0, &[EOWYN])
            .actions(&[
                ME.casts(EOWYN),
                Resolve,
                // The Angel is the one creature with greater power, so the trigger takes it.
                Resolve,
                THEM.has(Zone::Exile, ANGEL, 1),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(EOWYN),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(17),
                THEM.controls(WHITE, 1),
            ]),
    ];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (RADAGAST, UNSHARED_TYPE),
    (RINGSIGHT, SHARED_COLOR),
    (WITCH_KING, LEAST_POWER),
    (BOOTS, NONBASIC_LANDWALK),
    (EOWYN, COLORS_OF_EXILED),
];
