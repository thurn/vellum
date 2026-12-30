//! Loyalty abilities that shape a chosen player's next turn or give that player an emblem that
//! copies ([CR 114.2](https://yawgatog.com/resources/magic-rules/#R1142)), and an ability that
//! returns its card attacking once two opponents are attacked
//! ([`vellum_card::Condition::DeclareAttackersWithMultipleDefenders`]).

use vellum_card::{CounterKind, TurnStep};
use vellum_engine::{DecisionKind, Zone};
use vellum_scenario::{Action, P0, P1, P2, Permanent, Pick, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to, stack, wins};

use crate::{names, props};

const ROWAN: &str = names::ROWAN_KENRITH;
const WILL: &str = names::WILL_KENRITH;
const PHOENIX: &str = names::NEMESIS_PHOENIX;
const OATH: &str = names::WARRIORS_OATH;
const SORCERER: &str = names::PRODIGAL_SORCERER;
const BOLT: &str = names::LIGHTNING_BOLT;
const DIVINATION: &str = names::DIVINATION;
const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;
const BEARS: &str = names::GRIZZLY_BEARS;
const ELK: &str = props::VANILLA.card;

const fn walker(card: &'static str, loyalty: u8) -> Permanent {
    Permanent::new(card).counters(CounterKind::Loyalty, loyalty)
}

const TABLE: Scenario = Scenario::new("a walker's table")
    .library(P0, &[ISLAND; 8])
    .library(P1, &[ISLAND; 8]);

const ROWANS: &[Scenario] = &[
    TABLE
        .titled("Rowan makes the targeted player's creatures attack during their next turn only")
        .permanents(P0, &[walker(ROWAN, 4)])
        .battlefield(P1, &[BEARS])
        .actions(&[
            ME.activates(ROWAN, 0),
            ME.targets_player(THEM),
            Resolve,
            advance_to(2, TurnStep::BeginningOfCombat),
            Player(P1).passes(),
            // The Bears must attack, the player or Rowan.
            Player(P1).answers(DecisionKind::AttackTarget, Pick::DefendingPlayer),
            advance_to(2, TurnStep::PostcombatMain),
            ME.life(18),
            // Nothing makes them attack on their turn after that one.
            advance_to(4, TurnStep::BeginningOfCombat),
            Player(P1).passes(),
            Player(P1).done_attacking(),
            advance_to(4, TurnStep::PostcombatMain),
            ME.life(18),
        ]),
    TABLE
        .titled("Rowan damages only the targeted player's tapped creatures")
        .permanents(P0, &[walker(ROWAN, 4)])
        .permanents(P1, &[Permanent::new(BEARS).tapped()])
        .battlefield(P1, &[ELK])
        .actions(&[
            ME.activates(ROWAN, 1),
            ME.targets_player(THEM),
            Resolve,
            THEM.controls(BEARS, 0),
            THEM.controls(ELK, 1),
        ]),
    TABLE
        .titled("Rowan's emblem copies an ability that isn't a mana ability")
        .interaction(&[SORCERER])
        .permanents(P0, &[walker(ROWAN, 9)])
        .battlefield(P0, &[SORCERER])
        .actions(&[
            ME.activates(ROWAN, 2),
            ME.targets_player(ME),
            Resolve,
            ME.activates(SORCERER, 0),
            ME.targets_player(THEM),
            stack(2),
            Resolve,
            ME.targets_player(THEM),
            Resolve,
            Resolve,
            THEM.life(18),
        ]),
];

const WILLS: &[Scenario] = &[
    TABLE
        .titled("Will's emblem copies an instant, and tapping for mana copies nothing")
        .interaction(&[BOLT])
        .permanents(P0, &[walker(WILL, 9)])
        .battlefield(P0, &[MOUNTAIN])
        .hand(P0, &[BOLT])
        .actions(&[
            ME.activates(WILL, 2),
            ME.targets_player(ME),
            Resolve,
            ME.casts(BOLT),
            ME.targets_player(THEM),
            stack(2),
            Resolve,
            ME.targets_player(THEM),
            Resolve,
            Resolve,
            THEM.life(14),
        ]),
    TABLE
        .titled("Will takes a creature's abilities and size until your next turn")
        .interaction(&[SORCERER])
        .permanents(P0, &[walker(WILL, 4)])
        .battlefield(P1, &[SORCERER])
        .actions(&[
            ME.activates(WILL, 0),
            ME.target_count(1),
            Resolve,
            THEM.pt(SORCERER, 0, 3),
            advance_to(2, TurnStep::BeginningOfCombat),
            Player(P1).passes(),
            Player(P1).done_attacking(),
            advance_to(3, TurnStep::PrecombatMain),
            THEM.pt(SORCERER, 1, 1),
        ]),
    TABLE
        .titled("Will's card draw makes that player's sorceries cost two less")
        .interaction(&[DIVINATION])
        .permanents(P0, &[walker(WILL, 4)])
        .battlefield(P0, &[ISLAND])
        .hand(P0, &[DIVINATION])
        .actions(&[
            ME.activates(WILL, 1),
            ME.targets_player(ME),
            Resolve,
            ME.has_cards(Zone::Hand, 3),
            ME.casts(DIVINATION),
            Resolve,
            ME.has_cards(Zone::Hand, 4),
        ]),
];

const fn attacks(attacker: Player, defender: Player) -> Action {
    attacker.answers(
        DecisionKind::AttackTarget,
        Pick::Player {
            player: defender.seat(),
        },
    )
}

/// The first player's attack in a game of three, with the Phoenix in their graveyard.
const POD: Scenario = Scenario::new("a phoenix's table")
    .seats(3)
    .at(1, P0, TurnStep::BeginningOfCombat)
    .graveyard(P0, &[PHOENIX])
    .battlefield(P0, &[BEARS, ELK, MOUNTAIN, MOUNTAIN, MOUNTAIN])
    .library(P0, &[ISLAND; 3])
    .library(P1, &[ISLAND; 3])
    .library(P2, &[ISLAND; 3]);

const RETURNS: &[Scenario] = &[
    POD.titled("Nemesis Phoenix returns attacking while two opponents are attacked")
        .actions(&[
            Player(P0).attacks_with(BEARS),
            attacks(Player(P0), Player(P1)),
            Player(P0).attacks_with(ELK),
            attacks(Player(P0), Player(P2)),
            Player(P0).can_activate(PHOENIX, true),
            Player(P0).activates(PHOENIX, 0),
            Resolve,
            attacks(Player(P0), Player(P2)),
            Player(P0).controls(PHOENIX, 1),
        ]),
    POD.titled("Nemesis Phoenix stays put while one opponent is attacked")
        .interaction(&[BOLT])
        // The Bolt gives its holder a reason to keep priority.
        .hand(P0, &[BOLT])
        .actions(&[
            Player(P0).passes(),
            Player(P0).attacks_with(BEARS),
            attacks(Player(P0), Player(P1)),
            Player(P0).attacks_with(ELK),
            attacks(Player(P0), Player(P1)),
            Player(P0).can_activate(PHOENIX, false),
        ]),
];

const OATHS: &[Scenario] = &[TABLE
    .titled("Warrior's Oath loses the game in its extra turn's end step")
    .hand(P0, &[OATH])
    .battlefield(P0, &[MOUNTAIN, MOUNTAIN])
    .actions(&[
        ME.casts(OATH),
        Resolve,
        advance_to(2, TurnStep::PrecombatMain),
        ME.has_cards(Zone::Hand, 1),
        advance_to(2, TurnStep::End),
        stack(1),
        Resolve,
        wins(THEM),
    ])];

/// These scenarios under each card they exercise, for that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (ROWAN, ROWANS),
    (WILL, WILLS),
    (PHOENIX, RETURNS),
    (OATH, OATHS),
];
