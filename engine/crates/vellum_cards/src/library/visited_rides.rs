//! Attractions whose visit binds what follows to one thing: the cards it exiled, the combat phase it
//! added, or the creatures that a chosen opponent and then the visitor picked.

use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, P2, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const STORYBOOK: &str = names::STORYBOOK_RIDE;
const SHIP: &str = names::SWINGING_SHIP;
const TUNNEL: &str = names::TUNNEL_OF_LOVE;
const BOOTH: &str = names::INFORMATION_BOOTH;
const CUTTER: &str = names::LINE_CUTTER;
const BEARS: &str = props::GREEN_CREATURE.card;
const GIANT: &str = names::HILL_GIANT;
const FOREST: &str = names::FOREST;
const ISLAND: &str = names::ISLAND;
const PLAINS: &str = names::PLAINS;
const SWAMP: &str = names::SWAMP;
const THIRD: Player = Player(P2);

const EXILES: &[Scenario] = &[
    Scenario::new("Storybook Ride puts nothing back once the only card it exiled was played")
        .battlefield(P0, &[STORYBOOK])
        .library(P0, &[FOREST, ISLAND])
        .visits(P0, 6)
        .actions(&[
            Resolve,
            ME.has_cards(Zone::Exile, 1),
            ME.plays(FOREST),
            advance_to(1, TurnStep::End),
            stack(0),
            ME.controls(FOREST, 1),
            ME.library_top(&[ISLAND]),
        ]),
    Scenario::new("Storybook Ride puts back only its own card that was not played")
        .interaction(&[BOOTH])
        .battlefield(P0, &[STORYBOOK, BOOTH])
        .library(P0, &[FOREST, BEARS, ISLAND, PLAINS])
        .exile(P0, &[SWAMP])
        .visits(P0, 6)
        .actions(&[
            // Storybook Ride's ability goes on the stack last, so it resolves first.
            ME.chooses(DecisionKind::TriggerOrder, BOOTH),
            Resolve,
            // Both Attractions were visited before either ability resolved.
            ME.has_cards(Zone::Exile, 3),
            Resolve,
            ME.has(Zone::Hand, ISLAND, 1),
            ME.plays(FOREST),
            advance_to(1, TurnStep::End),
            stack(1),
            Resolve,
            ME.controls(FOREST, 1),
            ME.has(Zone::Exile, SWAMP, 1),
            ME.has_cards(Zone::Exile, 1),
            ME.library_top(&[PLAINS, BEARS]),
        ]),
    Scenario::new("Storybook Ride's cards can't be played on a later turn")
        .battlefield(P0, &[STORYBOOK])
        .library(P0, &[BEARS, ISLAND, ISLAND, ISLAND])
        .visits(P0, 6)
        .actions(&[
            Resolve,
            ME.has(Zone::Exile, BEARS, 1),
            advance_to(1, TurnStep::End),
            Resolve,
            advance_to(2, TurnStep::Upkeep),
            ME.has_cards(Zone::Exile, 0),
            ME.library_top(&[ISLAND, ISLAND, ISLAND, BEARS]),
        ]),
];

const COMBATS: &[Scenario] = &[
    Scenario::new("Swinging Ship adds a combat after the first and untaps what attacked")
        .battlefield(P0, &[SHIP, BEARS])
        .visits(P0, 6)
        .actions(&[
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            stack(0),
            ME.passes(),
            ME.attacks_with(BEARS),
            advance_to(1, TurnStep::EndOfCombat),
            THEM.life(18),
            ME.tapped(BEARS, 1),
            advance_to(1, TurnStep::BeginningOfCombat),
            stack(1),
            Resolve,
            ME.tapped(BEARS, 0),
            ME.passes(),
            ME.attacks_with(BEARS),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(16),
        ]),
    Scenario::new("two visits of Swinging Ship add two combats that each untap the attacker")
        .battlefield(P0, &[SHIP, SHIP, BEARS])
        .visits(P0, 6)
        .actions(&[
            Resolve,
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            advance_to(1, TurnStep::EndOfCombat),
            advance_to(1, TurnStep::BeginningOfCombat),
            stack(1),
            Resolve,
            ME.passes(),
            ME.attacks_with(BEARS),
            advance_to(1, TurnStep::EndOfCombat),
            ME.tapped(BEARS, 1),
            advance_to(1, TurnStep::BeginningOfCombat),
            stack(1),
            Resolve,
            ME.passes(),
            ME.attacks_with(BEARS),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(14),
        ]),
    Scenario::new("Swinging Ship visited after the first combat adds no combat")
        .interaction(&[CUTTER])
        .battlefield(P0, &[SHIP, BEARS, SWAMP, SWAMP, SWAMP, SWAMP])
        .hand(P0, &[CUTTER])
        .rolls(&[6])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(18),
            ME.casts(CUTTER),
            Resolve,
            Resolve,
            stack(1),
            Resolve,
            // The next combat is the other player's, with the attacker still tapped.
            advance_to(1, TurnStep::End),
            stack(0),
            ME.tapped(BEARS, 1),
            advance_to(2, TurnStep::BeginningOfCombat),
            stack(0),
            ME.tapped(BEARS, 1),
        ]),
];

const TUNNELS: &[Scenario] = &[
    Scenario::new("Tunnel of Love exiles both chosen creatures until the next end step")
        .battlefield(P0, &[TUNNEL, BEARS])
        .battlefield(P1, &[GIANT])
        .visits(P0, 6)
        .actions(&[
            Resolve,
            ME.yes(),
            ME.has(Zone::Exile, BEARS, 1),
            THEM.has(Zone::Exile, GIANT, 1),
            advance_to(1, TurnStep::End),
            Resolve,
            ME.controls(BEARS, 1),
            THEM.controls(GIANT, 1),
        ]),
    Scenario::new("Tunnel of Love's chosen creatures fight when they are not exiled")
        .battlefield(P0, &[TUNNEL, BEARS])
        .battlefield(P1, &[GIANT])
        .visits(P0, 6)
        .actions(&[
            Resolve,
            ME.no(),
            ME.has(Zone::Graveyard, BEARS, 1),
            THEM.controls(GIANT, 1),
            advance_to(1, TurnStep::End),
            stack(0),
        ]),
    Scenario::new("Tunnel of Love exiles the one creature that could be chosen")
        .battlefield(P0, &[TUNNEL])
        .battlefield(P1, &[GIANT])
        .visits(P0, 6)
        .actions(&[
            Resolve,
            ME.yes(),
            THEM.has(Zone::Exile, GIANT, 1),
            advance_to(1, TurnStep::End),
            Resolve,
            THEM.controls(GIANT, 1),
        ]),
    Scenario::new("a creature chosen alone for Tunnel of Love fights nothing, not even itself")
        .battlefield(P0, &[TUNNEL])
        .battlefield(P1, &[BEARS])
        .visits(P0, 6)
        .actions(&[Resolve, ME.no(), THEM.controls(BEARS, 1)]),
    Scenario::new("Tunnel of Love asks nothing when nobody controls a creature")
        .battlefield(P0, &[TUNNEL])
        .visits(P0, 6)
        .actions(&[Resolve, stack(0), ME.controls(TUNNEL, 1)]),
    Scenario::new(
        "only the opponent chosen for Tunnel of Love chooses, before its controller does",
    )
    .seats(3)
    .battlefield(P0, &[TUNNEL, BEARS, GIANT])
    .battlefield(P1, &[BEARS, GIANT])
    .battlefield(P2, &[BEARS, GIANT])
    .visits(P0, 6)
    .actions(&[
        Resolve,
        ME.chooses_player(THIRD),
        THIRD.picks(GIANT),
        ME.picks(BEARS),
        ME.no(),
        ME.controls(BEARS, 0),
        ME.controls(GIANT, 1),
        THEM.controls(BEARS, 1),
        THEM.controls(GIANT, 1),
        THIRD.controls(BEARS, 1),
        THIRD.controls(GIANT, 1),
    ]),
];

/// The cards these scenarios are about.
pub(crate) static BY_CARD: &[(&str, &[Scenario])] =
    &[(STORYBOOK, EXILES), (SHIP, COMBATS), (TUNNEL, TUNNELS)];
