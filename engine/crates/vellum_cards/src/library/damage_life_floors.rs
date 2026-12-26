//! "If you control a creature, damage that would reduce your life total to less than 1 reduces it
//! to 1 instead", a replacement of the life that damage has a player lose ([CR 120.4c]): "damage
//! that's been dealt is processed into its results, as modified by replacement effects that
//! interact with those results". It works from an emblem, for that emblem's player alone.
//!
//! [CR 120.4c]: https://yawgatog.com/resources/magic-rules/#R1204c

use vellum_engine::state::CounterKind;
use vellum_engine::{DecisionKind, Seat, TurnStep, Zone};
use vellum_scenario::{Action, GameFormat, P0, P1, P2, Permanent, Pick, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to, wins};

use crate::{names, props};

const SERRA: &str = names::SERRA_THE_BENEVOLENT;
const VANILLA: &str = props::VANILLA.card;
const BEARS: &str = props::GREEN_CREATURE.card;
const WOLF: &str = props::GREEN_WHITE_CREATURE.card;
const SHOCK: &str = names::SHOCK;
const SIGN: &str = names::SIGN_IN_BLOOD;

/// The answer to which player the creature `attacker` just chose attacks.
const fn attacks(attacker: Player, player: Seat) -> Action {
    attacker.answers(DecisionKind::AttackTarget, Pick::Player { player })
}

/// Player 0 is at 2 life and has six loyalty counters on Serra, enough for the emblem, which they
/// get in the main phase of turn 1.
const WITH_EMBLEM: Scenario = Scenario::setup()
    .life(P0, 2)
    .library(P0, &[names::PLAINS; 3])
    .library(P1, &[names::PLAINS; 3]);

const SERRA_AND_WOLF: &[Permanent] = &[
    Permanent::new(SERRA).counters(CounterKind::Loyalty, 6),
    Permanent::new(WOLF),
];
const SERRA_AND_VANILLA: &[Permanent] = &[
    Permanent::new(SERRA).counters(CounterKind::Loyalty, 6),
    Permanent::new(VANILLA),
];

pub const SCENARIOS: &[Scenario] = &[
    WITH_EMBLEM
        .titled("Two attackers together leave the emblem's player 1 life")
        .permanents(P0, SERRA_AND_WOLF)
        .battlefield(P1, &[BEARS, VANILLA])
        .actions(&[
            ME.activates(SERRA, 2),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.attacks_with(BEARS),
            THEM.attacks_with(VANILLA),
            ME.answers(DecisionKind::Blocker, Pick::Done),
            advance_to(2, TurnStep::PostcombatMain),
            ME.life(1),
        ]),
    WITH_EMBLEM
        .titled("The last creature protects its player as it dies to the same combat damage")
        .permanents(P0, SERRA_AND_VANILLA)
        .battlefield(P1, &[BEARS, WOLF])
        .actions(&[
            ME.activates(SERRA, 2),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.attacks_with(BEARS),
            THEM.attacks_with(WOLF),
            ME.chooses(DecisionKind::Blocker, VANILLA),
            ME.chooses(DecisionKind::BlockTarget, BEARS),
            advance_to(2, TurnStep::PostcombatMain),
            ME.life(1),
            ME.controls(VANILLA, 0),
        ]),
    WITH_EMBLEM
        .titled("The emblem does nothing once the last creature has died before the damage")
        .interaction(&[SHOCK])
        .permanents(P0, SERRA_AND_VANILLA)
        .battlefield(P0, &[names::MOUNTAIN])
        .battlefield(P1, &[WOLF])
        .hand(P0, &[SHOCK])
        .actions(&[
            ME.activates(SERRA, 2),
            Resolve,
            ME.casts(SHOCK),
            ME.targets(VANILLA),
            Resolve,
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.attacks_with(WOLF),
            wins(THEM),
        ]),
    WITH_EMBLEM
        .titled("Noncombat damage leaves the emblem's player 1 life")
        .interaction(&[SHOCK])
        .permanents(P0, SERRA_AND_VANILLA)
        .battlefield(P0, &[names::MOUNTAIN])
        .hand(P0, &[SHOCK])
        .actions(&[
            ME.activates(SERRA, 2),
            Resolve,
            ME.casts(SHOCK),
            ME.targets_player(ME),
            Resolve,
            ME.life(1),
            ME.has(Zone::Graveyard, SHOCK, 1),
        ]),
    // The ruling: "Serra's emblem doesn't stop loss of life from effects that say that you lose
    // life."
    WITH_EMBLEM
        .titled("A loss of life that is no damage still takes the last of it")
        .interaction(&[SIGN])
        .permanents(P0, SERRA_AND_VANILLA)
        .battlefield(P1, &[names::SWAMP, names::SWAMP])
        .hand(P1, &[SIGN])
        .actions(&[
            ME.activates(SERRA, 2),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(2, TurnStep::PrecombatMain),
            THEM.casts(SIGN),
            THEM.targets_player(ME),
            Resolve,
            wins(THEM),
        ]),
    WITH_EMBLEM
        .titled("The emblem protects no opponent who controls a creature")
        .interaction(&[SHOCK])
        .life(P1, 2)
        .permanents(P0, SERRA_AND_VANILLA)
        .battlefield(P0, &[names::MOUNTAIN])
        .battlefield(P1, &[WOLF])
        .hand(P0, &[SHOCK])
        .actions(&[
            ME.activates(SERRA, 2),
            Resolve,
            ME.casts(SHOCK),
            ME.targets_player(THEM),
            Resolve,
            wins(ME),
        ]),
    Scenario::new("Of two players attacked at once, the emblem keeps only its own at 1 life")
        .seats(3)
        .format(GameFormat::Commander)
        .at(1, P0, TurnStep::PrecombatMain)
        .command_zone(P0, &[props::FLIER.card])
        .command_zone(P1, &[props::FLIER.card])
        .command_zone(P2, &[props::FLIER.card])
        .library(P0, &[names::PLAINS; 2])
        .library(P1, &[names::PLAINS; 2])
        .library(P2, &[names::PLAINS; 2])
        .life(P0, 2)
        .permanents(P0, SERRA_AND_VANILLA)
        .life(P2, 2)
        .battlefield(P1, &[WOLF, BEARS])
        .actions(&[
            ME.activates(SERRA, 2),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(2, TurnStep::BeginningOfCombat),
            Player(P1).passes(),
            Player(P1).attacks_with(WOLF),
            attacks(Player(P1), P0),
            Player(P1).attacks_with(BEARS),
            attacks(Player(P1), P2),
            ME.answers(DecisionKind::Blocker, Pick::Done),
            advance_to(2, TurnStep::PostcombatMain),
            Player(P0).life(1),
            Player(P2).life(0),
        ]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(SERRA, SCENARIOS)];
