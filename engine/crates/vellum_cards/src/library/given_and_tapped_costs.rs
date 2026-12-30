//! Costs that give or choose something: a creature type chosen as the spell is cast (see
//! [CR 601.2b]), life for each other player, a land beside an ability's own cost (see [CR 601.2f]),
//! mana for an opponent's hand, and a creature tapped as another attacks or blocks (see [CR 508.1h]).
//!
//! [CR 508.1h]: https://yawgatog.com/resources/magic-rules/#R5081h
//! [CR 601.2b]: https://yawgatog.com/resources/magic-rules/#R6012b
//! [CR 601.2f]: https://yawgatog.com/resources/magic-rules/#R6012f

use vellum_engine::card::{Castings, FaceIx};
use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::names;

/// {2}{G}: "As an additional cost to cast this spell, choose a creature type."
const CALLER: &str = names::CALLER_OF_THE_HUNT;
/// "If you control a Forest, rather than pay this spell's mana cost, you may have each other player
/// gain 5 life."
const CUTTER: &str = names::SKYSHROUD_CUTTER;
/// A 4/4 that "can't attack or block unless you tap an untapped creature you control".
const HOLLOW: &str = names::HOLLOW_WARRIOR;
const SUPPRESSION: &str = names::BRUTAL_SUPPRESSION;
const TABLE: &str = names::BARGAINING_TABLE;
const WAR_TAX: &str = names::WAR_TAX;
/// {3}, {T}: search for a Rebel.
const SERGEANT: &str = names::RAMOSIAN_SERGEANT;
const CLONE: &str = names::CLONE;
const BEARS: &str = names::GRIZZLY_BEARS;
const LLANOWAR: &str = names::LLANOWAR_ELVES;
const FOREST: &str = names::FOREST;
const ISLAND: &str = names::ISLAND;
const PLAINS: &str = names::PLAINS;

const TO_COMBAT: Action = advance_to(1, TurnStep::BeginningOfCombat);
const TO_MAIN: Action = advance_to(1, TurnStep::PostcombatMain);

const CHOOSES_AS_CAST: &[Scenario] = &[
    Scenario::new("Caller of the Hunt counts the type chosen as it was cast")
        .battlefield(P0, &[FOREST, FOREST, FOREST, BEARS])
        .battlefield(P1, &[BEARS])
        .hand(P0, &[CALLER])
        .actions(&[
            ME.casts(CALLER),
            ME.chooses_named("Bear"),
            stack(1),
            Resolve,
            ME.pt(CALLER, 2, 2),
        ]),
    // "When copying a permanent, any choices that have been made for that permanent aren't copied"
    // (see CR 707.6), and the Clone was cast without this one, so it is a 0/0.
    Scenario::new("a Clone of Caller of the Hunt has no type chosen")
        .interaction(&[CLONE])
        .battlefield(
            P0,
            &[
                FOREST, FOREST, FOREST, ISLAND, ISLAND, ISLAND, ISLAND, BEARS, BEARS,
            ],
        )
        .hand(P0, &[CALLER, CLONE])
        .actions(&[
            ME.casts(CALLER),
            ME.chooses_named("Bear"),
            Resolve,
            ME.casts(CLONE),
            Resolve,
            ME.picks_up_to(CALLER),
            ME.controls(CALLER, 1),
            ME.has(Zone::Graveyard, CLONE, 1),
            ME.pt(CALLER, 2, 2),
        ]),
];

const GIVES_LIFE: &[Scenario] =
    &[
        Scenario::new("Skyshroud Cutter costs life for the opponent instead of mana")
            .battlefield(P0, &[FOREST])
            .hand(P0, &[CUTTER])
            .actions(&[
                Action::Cast {
                    player: P0,
                    card: CUTTER,
                    face: FaceIx::FRONT,
                    costs: Castings::only(0),
                },
                THEM.life(25),
                ME.life(20),
                Resolve,
                ME.controls(CUTTER, 1),
                ME.tapped(FOREST, 0),
            ]),
    ];

const TAPS_TO_ATTACK: &[Scenario] = &[
    Scenario::new("Hollow Warrior attacks as its controller taps the other creature")
        .battlefield(P0, &[HOLLOW, BEARS])
        .actions(&[
            TO_COMBAT,
            ME.passes(),
            ME.attacks_with(HOLLOW),
            advance_to(1, TurnStep::DeclareAttackers),
            ME.tapped(BEARS, 1),
            ME.attacking(BEARS, 0),
            TO_MAIN,
            THEM.life(16),
        ]),
    Scenario::new("a creature tapped for Hollow Warrior makes no mana for War Tax")
        .interaction(&[WAR_TAX, LLANOWAR])
        .battlefield(P0, &[HOLLOW, LLANOWAR, BEARS, ISLAND, ISLAND, WAR_TAX])
        .actions(&[
            ME.activates(WAR_TAX, 0),
            ME.x(1),
            Resolve,
            TO_COMBAT,
            ME.passes(),
            ME.attacks_with(HOLLOW),
            advance_to(1, TurnStep::DeclareAttackers),
            ME.attacking(HOLLOW, 1),
            ME.tapped(BEARS, 1),
            ME.tapped(LLANOWAR, 1),
        ]),
];

const TAXES_ATTACKS: &[Scenario] =
    &[
        Scenario::new("War Tax's X is owed for each attacking creature")
            .battlefield(P0, &[BEARS, BEARS, FOREST, FOREST, FOREST])
            .battlefield(P1, &[WAR_TAX, ISLAND, ISLAND, ISLAND])
            .actions(&[
                THEM.activates(WAR_TAX, 0),
                THEM.x(2),
                TO_COMBAT,
                ME.passes(),
                ME.attacks_with(BEARS),
                advance_to(1, TurnStep::DeclareAttackers),
                ME.attacking(BEARS, 1),
                ME.tapped(FOREST, 2),
            ]),
    ];

const COSTS_A_LAND: &[Scenario] =
    &[
        Scenario::new("Brutal Suppression takes a land for a Rebel's ability")
            .interaction(&[SERGEANT])
            .battlefield(P0, &[SERGEANT, PLAINS, PLAINS, PLAINS])
            .battlefield(P1, &[SUPPRESSION])
            .library(P0, &[SERGEANT])
            .actions(&[
                ME.activates(SERGEANT, 0),
                ME.controls(PLAINS, 2),
                ME.has(Zone::Graveyard, PLAINS, 1),
                Resolve,
                ME.picks_up_to(SERGEANT),
                ME.controls(SERGEANT, 2),
            ]),
    ];

const COUNTS_A_HAND: &[Scenario] =
    &[
        Scenario::new("Bargaining Table costs one mana for each card in the opponent's hand")
            .battlefield(P0, &[TABLE, ISLAND, ISLAND, ISLAND])
            .hand(P1, &[BEARS, BEARS])
            .library(P0, &[FOREST, FOREST])
            .actions(&[
                ME.activates(TABLE, 0),
                ME.tapped(ISLAND, 2),
                Resolve,
                ME.has(Zone::Hand, FOREST, 1),
            ]),
    ];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (CALLER, CHOOSES_AS_CAST),
    (CUTTER, GIVES_LIFE),
    (HOLLOW, TAPS_TO_ATTACK),
    (WAR_TAX, TAXES_ATTACKS),
    (SUPPRESSION, COSTS_A_LAND),
    (TABLE, COUNTS_A_HAND),
];
