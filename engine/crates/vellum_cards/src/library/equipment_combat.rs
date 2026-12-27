//! Combat abilities of Equipment and attackers: "becomes blocked by one or more", which triggers
//! once however many blockers match ([CR 603.2c]), an optional cost that returns a permanent to
//! its owner's hand, and a choice the defending player makes ([CR 508.5]).
//!
//! [CR 508.5]: https://yawgatog.com/resources/magic-rules/#R5085
//! [CR 603.2c]: https://yawgatog.com/resources/magic-rules/#R6032c

use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, P2, Pick, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to, stack};

use crate::names;

const BLADE: &str = names::HEDRON_BLADE;
const HAMMER: &str = names::SLAB_HAMMER;
const BANE: &str = names::BANE_OF_BALA_GED;
const BEARS: &str = names::GRIZZLY_BEARS;
const GIANT: &str = names::HILL_GIANT;
const WALL: &str = names::STEEL_WALL;
const MEMNITE: &str = names::MEMNITE;
const THEFT: &str = names::MAGNETIC_THEFT;
const ANNEX: &str = names::ANNEX;
const FOREST: &str = names::FOREST;
const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;
const WALKER: &str = names::JACE_BELEREN;
/// The third player.
const OTHER: Player = Player(P2);

/// Player 0's Bears wear the Blade and attack.
const BLADED: Scenario = Scenario::setup()
    .battlefield(P0, &[BEARS, BLADE, ISLAND, ISLAND, MOUNTAIN])
    .library(P0, &[ISLAND, ISLAND])
    .library(P1, &[ISLAND, ISLAND]);

const BLOCKED: &[Scenario] = &[
    BLADED
        .titled("Two colorless blockers and a red one give the Blade's creature deathtouch once")
        .battlefield(P1, &[WALL, MEMNITE, GIANT])
        .actions(&[
            ME.activates(BLADE, 2),
            ME.attacks_with(BEARS),
            Action::choose(P1, DecisionKind::Blocker, WALL),
            Action::choose(P1, DecisionKind::Blocker, MEMNITE),
            Action::choose(P1, DecisionKind::Blocker, GIANT),
            advance_to(1, TurnStep::DeclareBlockers),
            stack(1),
            Resolve,
            stack(0),
        ]),
    BLADED
        .titled("A red blocker alone gives the Blade's creature nothing")
        .battlefield(P1, &[GIANT])
        .actions(&[
            ME.activates(BLADE, 2),
            ME.attacks_with(BEARS),
            Action::choose(P1, DecisionKind::Blocker, GIANT),
            advance_to(1, TurnStep::DeclareBlockers),
            stack(0),
        ]),
    BLADED
        .titled("The creature that was blocked keeps deathtouch after the Blade moves")
        .interaction(&[THEFT])
        .battlefield(P0, &[BEARS, BLADE, ISLAND, ISLAND, MOUNTAIN, MEMNITE])
        .hand(P0, &[THEFT])
        .battlefield(P1, &[WALL])
        .actions(&[
            ME.activates(BLADE, 2),
            ME.targets(BEARS),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            ME.done_attacking(),
            ME.passes(),
            Action::choose(P1, DecisionKind::Blocker, WALL),
            advance_to(1, TurnStep::DeclareBlockers),
            stack(1),
            ME.casts(THEFT),
            ME.targets(MEMNITE),
            Resolve,
            Resolve,
            advance_to(1, TurnStep::EndOfCombat),
            THEM.has(Zone::Graveyard, WALL, 1),
        ]),
];

/// Player 0's Bears wear the Hammer and attack.
const HAMMERED: Scenario = Scenario::setup()
    .battlefield(P0, &[BEARS, HAMMER, ISLAND, ISLAND, FOREST])
    .library(P0, &[ISLAND, ISLAND])
    .library(P1, &[ISLAND, ISLAND]);

const RETURNED: &[Scenario] = &[
    HAMMERED
        .titled("Returning a land gives the Hammer's creature +2/+2")
        .actions(&[
            ME.activates(HAMMER, 1),
            ME.attacks_with(BEARS),
            advance_to(1, TurnStep::DeclareAttackers),
            Resolve,
            ME.picks_up_to(FOREST),
            ME.pt(BEARS, 4, 4),
            ME.has(Zone::Hand, FOREST, 1),
        ]),
    HAMMERED
        .titled("Declining to return a land gives nothing")
        .actions(&[
            ME.activates(HAMMER, 1),
            ME.attacks_with(BEARS),
            advance_to(1, TurnStep::DeclareAttackers),
            Resolve,
            ME.answers(DecisionKind::ChooseUpTo, Pick::Done),
            ME.pt(BEARS, 2, 2),
            ME.has(Zone::Hand, FOREST, 0),
        ]),
    Scenario::setup()
        .titled("A borrowed land returns to its owner's hand")
        .interaction(&[ANNEX])
        .battlefield(
            P0,
            &[
                BEARS, HAMMER, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND,
            ],
        )
        .hand(P0, &[ANNEX])
        .battlefield(P1, &[FOREST])
        .library(P0, &[ISLAND, ISLAND])
        .library(P1, &[ISLAND, ISLAND])
        .actions(&[
            ME.casts(ANNEX),
            ME.targets(FOREST),
            Resolve,
            ME.activates(HAMMER, 1),
            ME.attacks_with(BEARS),
            advance_to(1, TurnStep::DeclareAttackers),
            Resolve,
            ME.picks_up_to(FOREST),
            THEM.has(Zone::Hand, FOREST, 1),
            advance_to(1, TurnStep::DeclareBlockers),
            ME.pt(BEARS, 4, 4),
            ME.has(Zone::Hand, FOREST, 0),
        ]),
];

const fn attacks(defender: Player) -> Action {
    Player(P0).answers(
        DecisionKind::AttackTarget,
        Pick::Player {
            player: defender.seat(),
        },
    )
}

const EXILED: &[Scenario] = &[
    Scenario::new("Only the attacked one of two opponents exiles two permanents")
        .seats(3)
        .battlefield(P0, &[BANE])
        .battlefield(P1, &[BEARS, FOREST])
        .battlefield(P2, &[GIANT, MEMNITE, FOREST])
        .library(P0, &[ISLAND, ISLAND])
        .library(P1, &[ISLAND, ISLAND])
        .library(P2, &[ISLAND, ISLAND])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BANE),
            attacks(OTHER),
            advance_to(1, TurnStep::DeclareAttackers),
            Resolve,
            OTHER.picks(GIANT),
            OTHER.picks(MEMNITE),
            OTHER.controls(FOREST, 1),
            OTHER.controls(GIANT, 0),
            OTHER.controls(MEMNITE, 0),
            THEM.controls(BEARS, 1),
            THEM.controls(FOREST, 1),
        ]),
    Scenario::new("A defending player with one permanent exiles it")
        .battlefield(P0, &[BANE])
        .battlefield(P1, &[BEARS])
        .library(P0, &[ISLAND, ISLAND])
        .library(P1, &[ISLAND, ISLAND])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BANE),
            advance_to(1, TurnStep::DeclareAttackers),
            Resolve,
            THEM.controls(BEARS, 0),
            THEM.has(Zone::Exile, BEARS, 1),
        ]),
    Scenario::new("The attacked planeswalker's controller exiles permanents")
        .interaction(&[WALKER])
        .battlefield(P0, &[BANE])
        .battlefield(P1, &[WALKER, BEARS, FOREST])
        .library(P0, &[ISLAND, ISLAND])
        .library(P1, &[ISLAND, ISLAND])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BANE),
            ME.chooses(DecisionKind::AttackTarget, WALKER),
            advance_to(1, TurnStep::DeclareAttackers),
            Resolve,
            THEM.picks(WALKER),
            THEM.picks(BEARS),
            THEM.has(Zone::Exile, WALKER, 1),
            THEM.has(Zone::Exile, BEARS, 1),
            THEM.controls(FOREST, 1),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] =
    &[(BLADE, BLOCKED), (HAMMER, RETURNED), (BANE, EXILED)];
