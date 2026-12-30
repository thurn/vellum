//! Planeswalking instructions in games without a planar deck, and cascade given to the next spell
//! a targeted player casts ([`vellum_card::KeywordEffect::MayPlaneswalk`],
//! [`vellum_card::NextSpellEffect::NextCascadeFor`]).
//!
//! [CR 701.31a](https://yawgatog.com/resources/magic-rules/#R70131a): "A player may planeswalk only
//! during a Planechase game. Only the planar controller may planeswalk."
//! [CR 702.85a](https://yawgatog.com/resources/magic-rules/#R70285a): "Cascade is a triggered
//! ability that functions only while the spell with cascade is on the stack."

use vellum_card::{Colors, ManaColor};
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, P2, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to};

use crate::names;

const START: &str = names::START_THE_TARDIS;
const SUSAN: &str = names::SUSAN_FOREMAN;
const BIGGER: &str = names::BIGGER_ON_THE_INSIDE;
const TARDIS: &str = names::TARDIS;

const BEARS: &str = names::GRIZZLY_BEARS;
const THOPTER: &str = names::ORNITHOPTER;
const SHOCK: &str = names::SHOCK;
const STRIKE: &str = names::LIGHTNING_STRIKE;
const DISENCHANT: &str = names::DISENCHANT;
const DIVINATION: &str = names::DIVINATION;
const FOREST: &str = names::FOREST;
const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;
const SWAMP: &str = names::SWAMP;
const PLAINS: &str = names::PLAINS;

/// Start the TARDIS: surveil, draw and no planeswalk offer.
pub const START_SCENARIOS: &[Scenario] =
    &[
        Scenario::new("Start the TARDIS surveils 2, draws and offers no planeswalk")
            .battlefield(P0, &[ISLAND, ISLAND])
            .hand(P0, &[START])
            .library(P0, &[SWAMP, FOREST, PLAINS])
            .actions(&[
                ME.casts(START),
                Resolve,
                ME.picks_up_to(SWAMP),
                ME.done_picking(),
                ME.has(Zone::Graveyard, SWAMP, 1),
                ME.has(Zone::Hand, FOREST, 1),
                ME.has(Zone::Graveyard, START, 1),
            ]),
    ];

/// Susan Foreman: her planeswalk replacement stays dormant and she still taps for mana.
pub const SUSAN_SCENARIOS: &[Scenario] =
    &[
        Scenario::new("Susan Foreman's mana casts Start the TARDIS and nothing planeswalks")
            .interaction(&[START])
            .battlefield(P0, &[SUSAN, ISLAND])
            .hand(P0, &[START])
            .library(P0, &[SWAMP, FOREST, PLAINS])
            .actions(&[
                ME.casts(START),
                Resolve,
                ME.picks_up_to(SWAMP),
                ME.done_picking(),
                ME.has(Zone::Hand, FOREST, 1),
            ]),
    ];

/// TARDIS: with a Time Lord its attack gives the next spell cascade; without one it doesn't.
pub const TARDIS_SCENARIOS: &[Scenario] = &[
    Scenario::new("TARDIS attacking beside a Time Lord gives the next spell cascade")
        .interaction(&[SUSAN, DIVINATION, SHOCK])
        .battlefield(P0, &[TARDIS, SUSAN, BEARS, ISLAND, ISLAND, ISLAND])
        .hand(P0, &[DIVINATION])
        .library(P0, &[SHOCK, PLAINS, PLAINS, PLAINS, PLAINS])
        .actions(&[
            ME.activates(TARDIS, 1),
            ME.picks(BEARS),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(TARDIS),
            ME.done_attacking(),
            advance_to(1, TurnStep::DeclareAttackers),
            Resolve,
            advance_to(1, TurnStep::PostcombatMain),
            ME.casts(DIVINATION),
            ME.chooses(DecisionKind::CastOffer, SHOCK),
            ME.targets_player(THEM),
            Resolve,
            Resolve,
            THEM.life(16),
        ]),
    Scenario::new("TARDIS attacking without a Time Lord gives no cascade")
        .interaction(&[DIVINATION, SHOCK])
        .battlefield(P0, &[TARDIS, BEARS, ISLAND, ISLAND, ISLAND])
        .hand(P0, &[DIVINATION])
        .library(P0, &[SHOCK, PLAINS, PLAINS, PLAINS, PLAINS])
        .actions(&[
            ME.activates(TARDIS, 1),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(TARDIS),
            advance_to(1, TurnStep::PostcombatMain),
            ME.casts(DIVINATION),
            Resolve,
            ME.has(Zone::Hand, SHOCK, 1),
        ]),
];

const THIRD: Player = Player(P2);

/// Bigger on the Inside enchants an Ornithopter, whose granted ability targets `THEM`.
const BIGGER_LANDS: &[&str] = &[
    THOPTER, FOREST, FOREST, FOREST, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN,
];

/// Bigger on the Inside: the targeted player chooses the color and gets the cascade, even after
/// another player casts first or the Aura leaves.
pub const BIGGER_SCENARIOS: &[Scenario] = &[
    Scenario::new("the targeted player keeps the cascade after another player casts first")
        .interaction(&[STRIKE, SHOCK])
        .battlefield(P0, BIGGER_LANDS)
        .hand(P0, &[BIGGER, STRIKE])
        .hand(P1, &[STRIKE])
        .library(P0, &[SHOCK, PLAINS, PLAINS])
        .library(P1, &[SHOCK, PLAINS, PLAINS])
        .actions(&[
            ME.casts(BIGGER),
            ME.targets(THOPTER),
            Resolve,
            ME.activates_granted(THOPTER, 0),
            ME.targets_player(THEM),
            ME.passes(),
            THEM.chooses_color(Colors::RED),
            THEM.mana(ManaColor::Red, 2),
            ME.casts(STRIKE),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(17),
            ME.passes(),
            THEM.casts(STRIKE),
            THEM.targets_player(ME),
            THEM.chooses(DecisionKind::CastOffer, SHOCK),
            THEM.targets_player(ME),
            Resolve,
            Resolve,
            ME.life(15),
        ]),
    Scenario::new("the cascade stays with the targeted player after the Aura leaves")
        .interaction(&[STRIKE, SHOCK, DISENCHANT])
        .battlefield(P0, BIGGER_LANDS)
        .hand(P0, &[BIGGER])
        .hand(P1, &[DISENCHANT, STRIKE])
        .battlefield(P1, &[PLAINS, PLAINS])
        .library(P1, &[SHOCK, PLAINS, PLAINS])
        .actions(&[
            ME.casts(BIGGER),
            ME.targets(THOPTER),
            Resolve,
            ME.activates_granted(THOPTER, 0),
            ME.targets_player(THEM),
            THEM.casts(DISENCHANT),
            THEM.targets(BIGGER),
            Resolve,
            THEM.has(Zone::Graveyard, DISENCHANT, 1),
            ME.has(Zone::Graveyard, BIGGER, 1),
            Resolve,
            THEM.chooses_color(Colors::RED),
            THEM.casts(STRIKE),
            THEM.targets_player(ME),
            THEM.chooses(DecisionKind::CastOffer, SHOCK),
            THEM.targets_player(ME),
            Resolve,
            Resolve,
            ME.life(15),
        ]),
    Scenario::new("with three players only the targeted one gets mana and cascade")
        .seats(3)
        .interaction(&[STRIKE, SHOCK])
        .battlefield(P0, BIGGER_LANDS)
        .hand(P0, &[BIGGER])
        .hand(P2, &[STRIKE])
        .library(P2, &[SHOCK, PLAINS, PLAINS])
        .actions(&[
            ME.casts(BIGGER),
            ME.targets(THOPTER),
            Resolve,
            ME.activates_granted(THOPTER, 0),
            ME.targets_player(THIRD),
            Resolve,
            THIRD.chooses_color(Colors::RED),
            THIRD.mana(ManaColor::Red, 2),
            THEM.mana(ManaColor::Red, 0),
            THIRD.casts(STRIKE),
            THIRD.targets_player(ME),
            THIRD.chooses(DecisionKind::CastOffer, SHOCK),
            THIRD.targets_player(ME),
            Resolve,
            Resolve,
            ME.life(15),
        ]),
];

pub const BY_CARD: &[(&str, &[Scenario])] = &[
    (START, START_SCENARIOS),
    (SUSAN, SUSAN_SCENARIOS),
    (TARDIS, TARDIS_SCENARIOS),
    (BIGGER, BIGGER_SCENARIOS),
];
