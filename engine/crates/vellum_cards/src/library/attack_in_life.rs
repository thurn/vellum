//! A cost to attack that a resolved effect makes until its controller's next turn, in life
//! ([`vellum_card::Governed::AttackLifeCost`]) or in mana ([CR 508.1h]): who owes it, for attacking
//! what, and for how long. Also a planeswalker that is a commander, which costs {2} more to cast for
//! each time before ([CR 903.8]).
//!
//! [CR 508.1h]: https://yawgatog.com/resources/magic-rules/#R5081h
//! [CR 903.8]: https://yawgatog.com/resources/magic-rules/#R9038

use vellum_card::TurnStep;
use vellum_engine::{DecisionKind, Zone};
use vellum_scenario::{Action, P0, P1, P2, Pick, Scenario};
use vellum_scenario_types::{GameFormat, ME, Player, Resolve, THEM, advance_to};

use crate::{names, props};

const SIVITRI: &str = names::SIVITRI_DRAGON_MASTER;
const SPIRIT: &str = names::FORBIDDING_SPIRIT;
const URZA: &str = names::URZA_LORD_HIGH_ARTIFICER;
const REKI: &str = names::REKI_THE_HISTORY_OF_KAMIGAWA;
const PROPAGANDA: &str = names::PROPAGANDA;
const BOLT: &str = names::LIGHTNING_BOLT;
const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;
const PLAINS: &str = names::PLAINS;
const SWAMP: &str = names::SWAMP;
const GROUND: &str = props::VANILLA.card;
const FLIER: &str = props::FLIER.card;

const SECOND: Player = Player(P1);
const THIRD: Player = Player(P2);

const fn attacks(attacker: Player, defender: Player) -> Action {
    attacker.answers(
        DecisionKind::AttackTarget,
        Pick::Player {
            player: defender.seat(),
        },
    )
}

const TABLE: Scenario = Scenario::setup()
    .library(P0, &[PLAINS; 4])
    .library(P1, &[PLAINS; 4])
    .battlefield(P0, &[SIVITRI]);

const IN_LIFE: &[Scenario] = &[
    TABLE
        .titled("each creature that attacks Sivitri or its controller costs 2 life")
        .battlefield(P1, &[GROUND, FLIER])
        .actions(&[
            ME.activates(SIVITRI, 0),
            Resolve,
            ME.has_loyalty(SIVITRI, 5),
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.attacks_with(GROUND),
            THEM.chooses(DecisionKind::AttackTarget, SIVITRI),
            THEM.attacks_with(FLIER),
            THEM.answers(DecisionKind::AttackTarget, Pick::DefendingPlayer),
            advance_to(2, TurnStep::PostcombatMain),
            THEM.life(16),
        ]),
    TABLE
        .titled("a player with 1 life can't pay Sivitri's cost to attack")
        .life(P1, 1)
        .battlefield(P1, &[GROUND])
        .actions(&[
            ME.activates(SIVITRI, 0),
            Resolve,
            advance_to(2, TurnStep::PostcombatMain),
            THEM.life(1),
            THEM.tapped(GROUND, 0),
            ME.life(20),
            ME.has_loyalty(SIVITRI, 5),
        ]),
    // The effect is Sivitri's controller's, not Sivitri's.
    TABLE
        .titled("Sivitri's cost to attack outlasts Sivitri")
        .interaction(&[BOLT])
        .hand(P1, &[BOLT, BOLT])
        .battlefield(P1, &[GROUND, MOUNTAIN, MOUNTAIN])
        .actions(&[
            ME.activates(SIVITRI, 0),
            Resolve,
            advance_to(2, TurnStep::PrecombatMain),
            THEM.casts(BOLT),
            THEM.targets(SIVITRI),
            Resolve,
            THEM.casts(BOLT),
            THEM.targets(SIVITRI),
            Resolve,
            ME.controls(SIVITRI, 0),
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.attacks_with(GROUND),
            advance_to(2, TurnStep::PostcombatMain),
            THEM.life(18),
            ME.life(18),
        ]),
    TABLE
        .titled("Sivitri's cost to attack ends as its controller's next turn begins")
        .battlefield(P1, &[GROUND])
        .actions(&[
            ME.activates(SIVITRI, 0),
            Resolve,
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.done_attacking(),
            advance_to(4, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.attacks_with(GROUND),
            THEM.answers(DecisionKind::AttackTarget, Pick::DefendingPlayer),
            advance_to(4, TurnStep::PostcombatMain),
            THEM.life(20),
            ME.life(18),
        ]),
    TABLE
        .titled("only a creature that attacks Sivitri's controller owes the life")
        .seats(3)
        .library(P2, &[PLAINS; 4])
        .battlefield(P1, &[GROUND, FLIER])
        .actions(&[
            ME.activates(SIVITRI, 0),
            Resolve,
            advance_to(2, TurnStep::BeginningOfCombat),
            SECOND.passes(),
            SECOND.attacks_with(GROUND),
            attacks(SECOND, THIRD),
            SECOND.attacks_with(FLIER),
            attacks(SECOND, ME),
            advance_to(2, TurnStep::PostcombatMain),
            SECOND.life(18),
            THIRD.life(18),
        ]),
];

/// Player 1's creature may attack player 0 for 2 life or player 2 for {2}: whichever its controller
/// can pay is enough for it to attack.
const EITHER: Scenario = TABLE
    .seats(3)
    .interaction(&[PROPAGANDA])
    .library(P2, &[PLAINS; 4])
    .battlefield(P1, &[GROUND])
    .battlefield(P2, &[PROPAGANDA]);

const LIFE_OR_MANA: &[Scenario] = &[
    EITHER
        .titled("with no mana for Propaganda a creature attacks Sivitri's controller for life")
        .actions(&[
            ME.activates(SIVITRI, 0),
            Resolve,
            advance_to(2, TurnStep::BeginningOfCombat),
            SECOND.passes(),
            SECOND.attacks_with(GROUND),
            SECOND.answers(DecisionKind::AttackTarget, Pick::Player { player: P0 }),
            advance_to(2, TurnStep::PostcombatMain),
            SECOND.life(18),
            ME.life(18),
        ]),
    EITHER
        .titled("with no life for Sivitri a creature attacks past Propaganda for mana")
        .life(P1, 1)
        .battlefield(P1, &[GROUND, ISLAND, ISLAND])
        .actions(&[
            ME.activates(SIVITRI, 0),
            Resolve,
            advance_to(2, TurnStep::BeginningOfCombat),
            SECOND.passes(),
            SECOND.attacks_with(GROUND),
            advance_to(2, TurnStep::PostcombatMain),
            SECOND.life(1),
            SECOND.tapped(ISLAND, 2),
            THIRD.life(18),
        ]),
];

/// A Commander game of three in which player 0 leads with Sivitri, whom they have cast once.
const COMMANDED: &[Scenario] =
    &[
        Scenario::new("Sivitri costs {2} more to cast as a commander the second time")
            .seats(3)
            .format(GameFormat::Commander)
            .at(1, P0, TurnStep::PrecombatMain)
            .interaction(&[URZA, REKI])
            .command_zone(P0, &[SIVITRI])
            .command_zone(P1, &[URZA])
            .command_zone(P2, &[REKI])
            .library(P0, &[PLAINS; 4])
            .library(P1, &[PLAINS; 4])
            .library(P2, &[PLAINS; 4])
            .commander_casts(P0, 1)
            .battlefield(P0, &[ISLAND, ISLAND, ISLAND, SWAMP, SWAMP, SWAMP, PLAINS])
            .actions(&[
                ME.casts(SIVITRI),
                Resolve,
                ME.controls(SIVITRI, 1),
                ME.tapped(ISLAND, 3),
                ME.tapped(SWAMP, 3),
                ME.has(Zone::Command, SIVITRI, 0),
                ME.activates(SIVITRI, 0),
                Resolve,
                ME.has_loyalty(SIVITRI, 5),
            ]),
    ];

/// The same path for a cost in mana.
const IN_MANA: &[Scenario] = &[Scenario::new(
    "Forbidding Spirit's enters trigger makes each attacker cost {2} until its controller's turn",
)
.library(P0, &[PLAINS; 4])
.library(P1, &[PLAINS; 4])
.hand(P0, &[SPIRIT])
.battlefield(P0, &[PLAINS, PLAINS, PLAINS])
.battlefield(P1, &[FLIER, ISLAND, ISLAND])
.actions(&[
    ME.casts(SPIRIT),
    Resolve,
    Resolve,
    advance_to(2, TurnStep::BeginningOfCombat),
    THEM.passes(),
    THEM.attacks_with(FLIER),
    advance_to(2, TurnStep::PostcombatMain),
    THEM.tapped(ISLAND, 2),
])];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (SIVITRI, IN_LIFE),
    (SIVITRI, LIFE_OR_MANA),
    (SIVITRI, COMMANDED),
    (SPIRIT, IN_MANA),
];
