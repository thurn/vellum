//! Scenarios for combat-damage trigger doubling ([`vellum_card::TriggerCause::YourCreatureHitsPlayer`]),
//! counting players who have lost ([`vellum_card::Amount::PlayersLost`]), combat damage carried
//! excess, and opponents of a dead creature's last controller ([`vellum_card::Players::OpponentsOfController`]).

use vellum_card::CounterKind;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, P2, Scenario};
use vellum_scenario_types::{ME, Pick, Player, Resolve, THEM, advance_to, stack};

use crate::names;

const FELIX: &str = names::FELIX_FIVE_BOOTS;
const FROGANTUA: &str = names::RAMPANT_FROGANTUA;
const ELECTROMANCER: &str = names::OVERCLOCKED_ELECTROMANCER;
const BOUNTY_BOARD: &str = names::BOUNTY_BOARD;

const SCROLL_THIEF: &str = names::SCROLL_THIEF;
const ONGOING: &str = names::ONGOING_INVESTIGATION;
const CLUE: &str = "Clue Token";

const BEARS: &str = names::GRIZZLY_BEARS;
const LIONS: &str = names::SAVANNAH_LIONS;
const GIANT: &str = names::HILL_GIANT;
const CONTROL_MAGIC: &str = names::CONTROL_MAGIC;
const MURDER: &str = names::MURDER;
const SHOCK: &str = names::SHOCK;

const FOREST: &str = names::FOREST;
const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;
const PLAINS: &str = names::PLAINS;
const SWAMP: &str = names::SWAMP;

/// `Felix Five-Boots` doubles triggered abilities of permanents you control caused by your
/// creatures dealing combat damage to a player, preserving batched groups ([CR 510.2],
/// [CR 603.2c], [CR 603.2d]).
///
/// [CR 510.2]: https://yawgatog.com/resources/magic-rules/#R5102
/// [CR 603.2c]: https://yawgatog.com/resources/magic-rules/#R6032c
/// [CR 603.2d]: https://yawgatog.com/resources/magic-rules/#R6032d
pub const FELIX_SCENARIOS: &[Scenario] = &[
    Scenario::new("Felix doubles a creature's combat damage to a player trigger")
        .interaction(&[SCROLL_THIEF])
        .battlefield(P0, &[FELIX, SCROLL_THIEF])
        .library(P0, &[PLAINS; 4])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(SCROLL_THIEF),
            ME.answers(DecisionKind::Attacker, Pick::Done),
            advance_to(1, TurnStep::CombatDamage),
            stack(2),
            Resolve,
            Resolve,
            ME.has(Zone::Hand, PLAINS, 2),
        ]),
    Scenario::new("Felix doubles a batched combat damage trigger once for the group")
        .interaction(&[ONGOING])
        .battlefield(P0, &[FELIX, ONGOING, BEARS, LIONS])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            ME.attacks_with(LIONS),
            ME.answers(DecisionKind::Attacker, Pick::Done),
            advance_to(1, TurnStep::CombatDamage),
            stack(2),
            Resolve,
            Resolve,
            ME.controls(CLUE, 2),
        ]),
];

/// `Rampant Frogantua` counts players who have lost this game ([CR 104.3], [CR 800.4a]),
/// and mills that many cards on combat damage to put any number of lands tapped.
///
/// [CR 104.3]: https://yawgatog.com/resources/magic-rules/#R1043
/// [CR 800.4a]: https://yawgatog.com/resources/magic-rules/#R8004a
pub const FROGANTUA_SCENARIOS: &[Scenario] = &[
    Scenario::new("Rampant Frogantua gets +10/+10 when a player loses in a three-seat game")
        .seats(3)
        .interaction(&[SHOCK])
        .life(P2, 2)
        .battlefield(P0, &[FROGANTUA, MOUNTAIN])
        .hand(P0, &[SHOCK])
        .actions(&[
            ME.pt(FROGANTUA, 3, 3),
            ME.casts(SHOCK),
            ME.targets_player(Player(P2)),
            Resolve,
            ME.pt(FROGANTUA, 13, 13),
        ]),
    Scenario::new("Rampant Frogantua mills on combat damage and puts milled lands tapped")
        .battlefield(P0, &[FROGANTUA])
        .library(P0, &[FOREST, BEARS, FOREST, PLAINS])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(FROGANTUA),
            advance_to(1, TurnStep::CombatDamage),
            Resolve,
            ME.yes(),
            ME.picks_up_to(FOREST),
            ME.picks_up_to(FOREST),
            ME.controls(FOREST, 2),
            ME.has(Zone::Graveyard, BEARS, 1),
        ]),
];

/// `Overclocked Electromancer` doubles its power on attack and gains energy equal to excess
/// combat damage dealt to a creature, including earlier marked damage that turn.
pub const ELECTROMANCER_SCENARIOS: &[Scenario] = &[
    Scenario::new(
        "Overclocked Electromancer doubles power on attack and gets excess combat energy",
    )
    .battlefield(P0, &[ELECTROMANCER])
    .battlefield(P1, &[BEARS])
    .actions(&[
        advance_to(1, TurnStep::BeginningOfCombat),
        Resolve,
        ME.passes(),
        ME.attacks_with(ELECTROMANCER),
        Resolve,
        ME.pt(ELECTROMANCER, 4, 2),
        ME.passes(),
        THEM.chooses(DecisionKind::Blocker, BEARS),
        advance_to(1, TurnStep::CombatDamage),
        Resolve,
        ME.player_counters(CounterKind::Energy, 2),
    ]),
    Scenario::new("Overclocked Electromancer counts earlier marked damage toward excess")
        .interaction(&[SHOCK])
        .battlefield(P0, &[ELECTROMANCER, MOUNTAIN])
        .hand(P0, &[SHOCK])
        .battlefield(P1, &[GIANT])
        .actions(&[
            ME.casts(SHOCK),
            ME.targets(GIANT),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            Resolve,
            ME.passes(),
            ME.attacks_with(ELECTROMANCER),
            Resolve,
            ME.passes(),
            THEM.chooses(DecisionKind::Blocker, GIANT),
            advance_to(1, TurnStep::CombatDamage),
            Resolve,
            ME.player_counters(CounterKind::Energy, 3),
        ]),
];

/// `Bounty Board` rewards each opponent of the dead creature's last controller ([CR 608.2h]),
/// including when the creature was stolen or in a three-seat game.
///
/// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
pub const BOUNTY_SCENARIOS: &[Scenario] = &[
    Scenario::new("Bounty Board awards opponents of a stolen creature's last controller")
        .interaction(&[CONTROL_MAGIC, MURDER])
        .battlefield(
            P0,
            &[BOUNTY_BOARD, BEARS, LIONS, PLAINS, SWAMP, SWAMP, SWAMP],
        )
        .hand(P0, &[MURDER])
        .library(P0, &[PLAINS; 4])
        .battlefield(P1, &[ISLAND, ISLAND, ISLAND, ISLAND])
        .hand(P1, &[CONTROL_MAGIC])
        .library(P1, &[ISLAND; 4])
        .actions(&[
            ME.activates(BOUNTY_BOARD, 1),
            ME.targets(BEARS),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.answers(DecisionKind::Attacker, Pick::Done),
            advance_to(2, TurnStep::PrecombatMain),
            THEM.casts(CONTROL_MAGIC),
            THEM.targets(BEARS),
            Resolve,
            THEM.passes(),
            ME.casts(MURDER),
            ME.targets(BEARS),
            Resolve,
            ME.life(22),
            ME.has(Zone::Hand, PLAINS, 1),
            THEM.life(20),
        ]),
    Scenario::new(
        "Bounty Board awards both opponents of the dead creature's controller in three seats",
    )
    .seats(3)
    .interaction(&[MURDER])
    .battlefield(P0, &[BOUNTY_BOARD, LIONS, PLAINS, SWAMP, SWAMP, SWAMP])
    .hand(P0, &[MURDER])
    .library(P0, &[PLAINS; 4])
    .library(P1, &[ISLAND; 4])
    .battlefield(P2, &[BEARS])
    .library(P2, &[FOREST; 4])
    .actions(&[
        ME.activates(BOUNTY_BOARD, 1),
        ME.targets(BEARS),
        Resolve,
        ME.casts(MURDER),
        ME.targets(BEARS),
        Resolve,
        Resolve,
        ME.life(22),
        ME.has(Zone::Hand, PLAINS, 1),
        THEM.life(22),
        THEM.has(Zone::Hand, ISLAND, 1),
        Player(P2).life(20),
        Player(P2).has(Zone::Hand, FOREST, 0),
    ]),
];

pub(super) const BY_CARD: &[(&str, &[Scenario])] = &[
    (FELIX, FELIX_SCENARIOS),
    (FROGANTUA, FROGANTUA_SCENARIOS),
    (ELECTROMANCER, ELECTROMANCER_SCENARIOS),
    (BOUNTY_BOARD, BOUNTY_SCENARIOS),
];
