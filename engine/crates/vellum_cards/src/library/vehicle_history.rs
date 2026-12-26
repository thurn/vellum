//! Declarations last one combat. Combat damage to a player lasts the turn and belongs
//! to the exact source that dealt it.

use crate::names;
use vellum_card::CounterKind;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, Assertion, P0, P1, P2, Permanent, Pick, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

const CAR: &str = names::DAREDEVIL_DRAGSTER;
const HOPE: &str = names::HOPE_OF_GHIRAPUR;
const BEAR: &str = names::GRIZZLY_BEARS;
const LAND: &str = names::PLAINS;
const EXILE: &str = names::SWORDS_TO_PLOWSHARES;
const BOLT: &str = names::LIGHTNING_BOLT;
const VELOCITY: CounterKind = CounterKind::Velocity;
const COMBAT: Action = advance_to(1, TurnStep::BeginningOfCombat);
const END: Action = advance_to(1, TurnStep::EndOfCombat);
const MAIN: Action = advance_to(1, TurnStep::PostcombatMain);

const DRIVES: &[Scenario] = &[
    Scenario::new("A declared attacker gets its first velocity counter at end of combat")
        .battlefield(P0, &[CAR, BEAR])
        .actions(&[
            ME.activates(CAR, 1),
            Resolve,
            COMBAT,
            ME.passes(),
            ME.attacks_with(CAR),
            END,
            stack(1),
            Resolve,
            ME.counters(CAR, VELOCITY, 1),
        ]),
    Scenario::new("The second velocity counter leads to sacrifice and two cards")
        .permanents(
            P0,
            &[
                Permanent::new(CAR).counters(VELOCITY, 1),
                Permanent::new(BEAR),
            ],
        )
        .library(P0, &[LAND, LAND, LAND])
        .actions(&[
            ME.activates(CAR, 1),
            Resolve,
            COMBAT,
            ME.passes(),
            ME.attacks_with(CAR),
            END,
            Resolve,
            ME.has(Zone::Graveyard, CAR, 1),
            ME.has(Zone::Hand, LAND, 2),
        ]),
    Scenario::new("A Vehicle that left with one counter cannot gain its second")
        .interaction(&[EXILE])
        .hand(P0, &[EXILE])
        .permanents(
            P0,
            &[
                Permanent::new(CAR).counters(VELOCITY, 1),
                Permanent::new(BEAR),
                Permanent::new(LAND),
            ],
        )
        .library(P0, &[LAND, LAND, LAND])
        .actions(&[
            ME.activates(CAR, 1),
            Resolve,
            COMBAT,
            ME.passes(),
            ME.attacks_with(CAR),
            END,
            stack(1),
            ME.casts(EXILE),
            ME.targets(CAR),
            Resolve,
            Resolve,
            ME.has(Zone::Exile, CAR, 1),
            ME.has(Zone::Hand, LAND, 0),
        ]),
    Scenario::new("A Vehicle that left with two counters still draws two cards")
        .interaction(&[EXILE])
        .hand(P0, &[EXILE])
        .permanents(
            P0,
            &[
                Permanent::new(CAR).counters(VELOCITY, 2),
                Permanent::new(BEAR),
                Permanent::new(LAND),
            ],
        )
        .library(P0, &[LAND, LAND, LAND])
        .actions(&[
            ME.activates(CAR, 1),
            Resolve,
            COMBAT,
            ME.passes(),
            ME.attacks_with(CAR),
            END,
            stack(1),
            ME.casts(EXILE),
            ME.targets(CAR),
            Resolve,
            Resolve,
            ME.has(Zone::Exile, CAR, 1),
            ME.has(Zone::Hand, LAND, 2),
        ]),
    Scenario::new("A Vehicle that blocks gets a velocity counter on the other turn")
        .battlefield(P1, &[CAR, BEAR])
        .battlefield(P0, &[BEAR])
        .actions(&[
            COMBAT,
            ME.passes(),
            THEM.activates(CAR, 1),
            ME.attacks_with(BEAR),
            THEM.chooses(DecisionKind::Blocker, CAR),
            END,
            Resolve,
            THEM.counters(CAR, VELOCITY, 1),
        ]),
];

const RESTRICTED: Action = Action::assert(Assertion::CastAvailable {
    player: P1,
    zone: Zone::Hand,
    card: BOLT,
    available: false,
});

const THOPTER: &[Scenario] = &[
    Scenario::new(
        "Only combat damage enables the sacrifice and the restriction expires on your turn",
    )
    .interaction(&[BOLT])
    .battlefield(P0, &[HOPE])
    .battlefield(P1, &[names::MOUNTAIN, names::FOREST, names::FOREST])
    .hand(P0, &[LAND])
    .hand(P1, &[BEAR])
    .library(P0, &[LAND, LAND])
    .library(P1, &[BOLT, LAND])
    .actions(&[
        ME.can_activate(HOPE, false),
        COMBAT,
        ME.passes(),
        ME.attacks_with(HOPE),
        MAIN,
        THEM.life(19),
        ME.can_activate(HOPE, true),
        ME.activates(HOPE, 0),
        Resolve,
        ME.has(Zone::Graveyard, HOPE, 1),
        advance_to(2, TurnStep::PrecombatMain),
        RESTRICTED,
        THEM.casts(BEAR),
        Resolve,
        advance_to(3, TurnStep::Upkeep),
        ME.passes(),
        THEM.casts(BOLT),
        THEM.targets_player(ME),
        ME.life(17),
    ]),
    Scenario::new("Only the damaged player is a legal target among three players")
        .seats(3)
        .interaction(&[BOLT])
        .battlefield(P0, &[HOPE])
        .battlefield(P1, &[names::MOUNTAIN])
        .battlefield(P2, &[names::MOUNTAIN])
        .hand(P1, &[LAND])
        .library(P2, &[BOLT, LAND])
        .library(P1, &[BOLT, LAND])
        .actions(&[
            COMBAT,
            ME.passes(),
            ME.attacks_with(HOPE),
            ME.answers(DecisionKind::AttackTarget, Pick::Player { player: P1 }),
            MAIN,
            ME.activates(HOPE, 0),
            Resolve,
            advance_to(2, TurnStep::PrecombatMain),
            RESTRICTED,
            advance_to(3, TurnStep::PrecombatMain),
            Action::assert(Assertion::CastAvailable {
                player: P2,
                zone: Zone::Hand,
                card: BOLT,
                available: true,
            }),
        ]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(CAR, DRIVES), (HOPE, THOPTER)];
