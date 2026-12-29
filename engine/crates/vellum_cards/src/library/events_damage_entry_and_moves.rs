//! Scenarios for damage attribution per controller across departure and control changes
//! ([`vellum_card::Amount::DamageTakenFromThisTurn`]), entry cause per ability across two sources
//! ([`vellum_card::Condition::EnteredWithThisAbility`]), first life loss per opponent on their own
//! turn, battlefield-to-graveyard tracking by new identity, and fourth-activation delayed
//! sacrifice.

use vellum_engine::{DecisionKind, TurnStep, Zone, state::CounterKind};
use vellum_scenario::{Action, P0, P1, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::names;

const GROTHAMA: &str = names::GROTHAMA_ALL_DEVOURING;
const KODAMA: &str = names::KODAMA_OF_THE_EAST_TREE;
const VALGAVOTH: &str = names::VALGAVOTH_HARROWER_OF_SOULS;
const GERRARD: &str = names::GERRARD_WEATHERLIGHT_HERO;
const NALATHNI: &str = names::NALATHNI_DRAGON;

const BEARS: &str = names::GRIZZLY_BEARS;
const GIANT: &str = names::HILL_GIANT;
const SORCERER: &str = names::PRODIGAL_SORCERER;
const SHOCK: &str = names::SHOCK;
const BOLT: &str = names::LIGHTNING_BOLT;
const MURDER: &str = names::MURDER;
const UNSUMMON: &str = names::UNSUMMON;
const ACT_OF_TREASON: &str = names::ACT_OF_TREASON;
const MIRROR_BOX: &str = names::MIRROR_BOX;
const SOL_RING: &str = names::SOL_RING;
const BAUBLE: &str = names::MISHRAS_BAUBLE;
const GORYOS: &str = names::GORYOS_VENGEANCE;
const OOZE: &str = names::SCAVENGING_OOZE;

const FOREST: &str = names::FOREST;
const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;
const SWAMP: &str = names::SWAMP;

/// Grothama's granted attack trigger fights Grothama, and its leaves-the-battlefield trigger draws
/// each player cards equal to actual damage dealt to Grothama this turn by sources they controlled
/// at damage time, surviving control changes and departure ([CR 608.2h]).
///
/// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
pub const GROTHAMA_SCENARIOS: &[Scenario] = &[
    Scenario::new(
        "Grothama granted attack trigger fights it and each player draws for their damage",
    )
    .interaction(&[SHOCK, BOLT, MURDER])
    .battlefield(P0, &[GROTHAMA, BEARS, MOUNTAIN, SWAMP, SWAMP, SWAMP])
    .battlefield(P1, &[MOUNTAIN])
    .hand(P0, &[SHOCK, MURDER])
    .hand(P1, &[BOLT])
    .library(P0, &[FOREST, FOREST, FOREST, FOREST, FOREST, FOREST])
    .library(P1, &[ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND])
    .actions(&[
        ME.casts(SHOCK),
        ME.targets(GROTHAMA),
        Resolve,
        advance_to(1, TurnStep::BeginningOfCombat),
        ME.passes(),
        THEM.passes(),
        ME.attacks_with(BEARS),
        ME.done_attacking(),
        stack(1),
        Resolve,
        ME.yes(),
        ME.controls(BEARS, 0),
        ME.passes(),
        THEM.casts(BOLT),
        THEM.targets(GROTHAMA),
        Resolve,
        advance_to(1, TurnStep::PostcombatMain),
        ME.casts(MURDER),
        Resolve,
        stack(1),
        Resolve,
        ME.has_cards(Zone::Hand, 4),
        THEM.has_cards(Zone::Hand, 3),
    ]),
    Scenario::new("Grothama keeps damage attribution after source changes control and departure")
        .interaction(&[SORCERER, ACT_OF_TREASON, UNSUMMON])
        .battlefield(P0, &[GROTHAMA, MOUNTAIN, MOUNTAIN, MOUNTAIN, ISLAND])
        .battlefield(P1, &[SORCERER])
        .hand(P0, &[ACT_OF_TREASON, UNSUMMON])
        .library(P0, &[FOREST, FOREST, FOREST])
        .library(P1, &[ISLAND, ISLAND, ISLAND])
        .actions(&[
            ME.passes(),
            THEM.activates(SORCERER, 0),
            THEM.targets(GROTHAMA),
            Resolve,
            ME.casts(ACT_OF_TREASON),
            ME.targets(SORCERER),
            Resolve,
            ME.activates(SORCERER, 0),
            ME.targets(GROTHAMA),
            Resolve,
            ME.casts(UNSUMMON),
            ME.targets(GROTHAMA),
            Resolve,
            stack(1),
            Resolve,
            // P0 has Grothama returned to hand + 1 drawn = 2 cards; P1 drew 1 card.
            ME.has_cards(Zone::Hand, 2),
            THEM.has_cards(Zone::Hand, 1),
        ]),
    Scenario::new("Grothama counts simultaneous combat damage from multiple blockers")
        .interaction(&[GIANT])
        .battlefield(P0, &[GROTHAMA])
        .battlefield(P1, &[GIANT, GIANT, BEARS])
        .library(P0, &[FOREST, FOREST])
        .library(
            P1,
            &[
                ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND,
            ],
        )
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(GROTHAMA),
            Action::choose(P1, DecisionKind::Blocker, GIANT),
            Action::choose(P1, DecisionKind::Blocker, GIANT),
            Action::choose(P1, DecisionKind::Blocker, BEARS),
            ME.chooses(DecisionKind::DamageDivision, GIANT),
            ME.chooses(DecisionKind::DamageDivision, GIANT),
            ME.chooses(DecisionKind::DamageDivision, BEARS),
            advance_to(1, TurnStep::PostcombatMain),
            ME.controls(GROTHAMA, 0),
            ME.has_cards(Zone::Hand, 0),
            THEM.has_cards(Zone::Hand, 8),
        ]),
];

/// Kodama of the East Tree's intervening "if" excludes only permanents put onto the battlefield
/// with that particular ability, not those put by another source with the same ability ([CR 603.4]).
///
/// [CR 603.4]: https://yawgatog.com/resources/magic-rules/#R6034
pub const KODAMA_SCENARIOS: &[Scenario] = &[
    Scenario::new("Kodama puts a permanent from hand without re-triggering itself")
        .interaction(&[SOL_RING, GIANT])
        .battlefield(P0, &[KODAMA, FOREST, FOREST])
        .hand(P0, &[BEARS, SOL_RING, GIANT])
        .actions(&[
            ME.casts(BEARS),
            Resolve,
            stack(1),
            Resolve,
            ME.picks_up_to(SOL_RING),
            ME.controls(SOL_RING, 1),
            stack(0),
            ME.has_cards(Zone::Hand, 1),
        ]),
    Scenario::new("Kodama excludes only its own put across two sources")
        .interaction(&[MIRROR_BOX, SOL_RING, BAUBLE])
        .battlefield(P0, &[MIRROR_BOX, KODAMA, KODAMA, FOREST, FOREST])
        .hand(P0, &[BEARS, SOL_RING, BAUBLE])
        .actions(&[
            ME.casts(BEARS),
            Resolve,
            // Both Kodamas trigger on Grizzly Bears entering.
            stack(2),
            Resolve,
            ME.picks_up_to(SOL_RING),
            // Sol Ring was put by Kodama A: only Kodama B triggers on Sol Ring entering.
            stack(2),
            Resolve,
            ME.picks_up_to(BAUBLE),
            ME.controls(SOL_RING, 1),
            ME.controls(BAUBLE, 1),
            // Bauble was put by Kodama B: Kodama A triggers, decline or empty hand.
            Resolve,
            Resolve,
            stack(0),
        ]),
];

/// Valgavoth tracks each opponent's first life loss on their own turn, even if Valgavoth entered
/// after that opponent had already lost life earlier in the turn.
pub const VALGAVOTH_SCENARIOS: &[Scenario] = &[
    Scenario::new("Valgavoth triggers once on opponent's turn and not on your turn")
        .interaction(&[SHOCK])
        .battlefield(P0, &[VALGAVOTH, MOUNTAIN])
        .battlefield(P1, &[MOUNTAIN, MOUNTAIN])
        .hand(P0, &[SHOCK])
        .hand(P1, &[SHOCK, SHOCK])
        .library(P0, &[FOREST, FOREST, FOREST])
        .library(P1, &[ISLAND, ISLAND])
        .actions(&[
            // On P0's turn, opponent losing life does not trigger Valgavoth.
            ME.casts(SHOCK),
            ME.targets_player(THEM),
            Resolve,
            ME.counters(VALGAVOTH, CounterKind::PlusOne, 0),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            THEM.passes(),
            ME.done_attacking(),
            advance_to(2, TurnStep::PrecombatMain),
            // On P1's turn, first life loss triggers Valgavoth.
            THEM.casts(SHOCK),
            THEM.targets_player(THEM),
            Resolve,
            stack(1),
            Resolve,
            ME.counters(VALGAVOTH, CounterKind::PlusOne, 1),
            ME.has_cards(Zone::Hand, 1),
            // Second life loss on P1's turn does not trigger Valgavoth.
            THEM.casts(SHOCK),
            THEM.targets_player(THEM),
            Resolve,
            stack(0),
            ME.counters(VALGAVOTH, CounterKind::PlusOne, 1),
        ]),
    Scenario::new("Valgavoth does not trigger if opponent lost life before it entered")
        .interaction(&[SHOCK, GORYOS])
        .battlefield(P0, &[SWAMP, SWAMP])
        .battlefield(P1, &[MOUNTAIN, MOUNTAIN])
        .hand(P0, &[GORYOS])
        .hand(P1, &[SHOCK, SHOCK])
        .graveyard(P0, &[VALGAVOTH])
        .library(P0, &[FOREST, FOREST])
        .library(P1, &[ISLAND, ISLAND])
        .actions(&[
            advance_to(2, TurnStep::PrecombatMain),
            THEM.casts(SHOCK),
            THEM.targets_player(THEM),
            Resolve,
            THEM.passes(),
            ME.casts(GORYOS),
            Resolve,
            ME.controls(VALGAVOTH, 1),
            THEM.casts(SHOCK),
            THEM.targets_player(THEM),
            Resolve,
            stack(0),
            ME.counters(VALGAVOTH, CounterKind::PlusOne, 0),
        ]),
];

/// Gerrard tracks battlefield-to-graveyard moves by new identity ([CR 400.7]) and still returns
/// qualifying cards even if Gerrard leaves the graveyard before its trigger resolves.
///
/// [CR 400.7]: https://yawgatog.com/resources/magic-rules/#R4007
pub const GERRARD_SCENARIOS: &[Scenario] = &[
    Scenario::new(
        "Gerrard exiles itself and returns artifact and creature cards that died this turn",
    )
    .interaction(&[BAUBLE, GIANT, MURDER])
    .battlefield(
        P0,
        &[
            GERRARD, BEARS, BAUBLE, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP,
        ],
    )
    .hand(P0, &[MURDER, MURDER])
    .graveyard(P0, &[GIANT])
    .actions(&[
        ME.activates(BAUBLE, 0),
        ME.targets_player(ME),
        Resolve,
        ME.casts(MURDER),
        ME.targets(BEARS),
        Resolve,
        ME.casts(MURDER),
        Resolve,
        stack(1),
        Resolve,
        ME.has(Zone::Exile, GERRARD, 1),
        ME.controls(BEARS, 1),
        ME.controls(BAUBLE, 1),
        ME.has(Zone::Graveyard, GIANT, 1),
    ]),
    Scenario::new("Gerrard still returns cards when Gerrard leaves the graveyard first")
        .interaction(&[MURDER, OOZE])
        .battlefield(
            P0,
            &[
                GERRARD, BEARS, OOZE, FOREST, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP,
            ],
        )
        .hand(P0, &[MURDER, MURDER])
        .actions(&[
            ME.casts(MURDER),
            ME.targets(BEARS),
            Resolve,
            ME.casts(MURDER),
            ME.targets(GERRARD),
            Resolve,
            stack(1),
            ME.activates(OOZE, 0),
            ME.targets(GERRARD),
            Resolve,
            ME.has(Zone::Exile, GERRARD, 1),
            Resolve,
            ME.controls(BEARS, 1),
        ]),
];

/// Nalathni Dragon schedules next-end-step sacrifice only when its fourth or later activation
/// resolves, and keeps banding.
pub const NALATHNI_SCENARIOS: &[Scenario] =
    &[
        Scenario::new("Nalathni Dragon survives three pumps and sacrifices at end step on fourth")
            .battlefield(P0, &[NALATHNI, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN])
            .actions(&[
                ME.activates(NALATHNI, 0),
                Resolve,
                ME.activates(NALATHNI, 0),
                Resolve,
                ME.activates(NALATHNI, 0),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.done_attacking(),
                advance_to(1, TurnStep::End),
                ME.controls(NALATHNI, 1),
                advance_to(3, TurnStep::PrecombatMain),
                ME.activates(NALATHNI, 0),
                Resolve,
                ME.activates(NALATHNI, 0),
                Resolve,
                ME.activates(NALATHNI, 0),
                Resolve,
                ME.activates(NALATHNI, 0),
                Resolve,
                advance_to(3, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.done_attacking(),
                advance_to(3, TurnStep::End),
                stack(1),
                Resolve,
                ME.controls(NALATHNI, 0),
            ]),
    ];

pub const BY_CARD: &[(&str, &[Scenario])] = &[
    (GROTHAMA, GROTHAMA_SCENARIOS),
    (KODAMA, KODAMA_SCENARIOS),
    (VALGAVOTH, VALGAVOTH_SCENARIOS),
    (GERRARD, GERRARD_SCENARIOS),
    (NALATHNI, NALATHNI_SCENARIOS),
];
