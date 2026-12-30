//! "Each creature they control attacks the other chosen player each combat if able": the creatures of
//! each of two players must attack the other one ([`vellum_card::Governed::AttackEachOther`],
//! [CR 508.1d]).
//!
//! [CR 508.1d]: https://yawgatog.com/resources/magic-rules/#R5081d

use vellum_card::CounterKind;
use vellum_engine::{DecisionKind, TurnStep};
use vellum_scenario::{Action, P0, P1, P2, Permanent, Pick, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to};

use crate::{names, props};

const WAR: &str = names::THE_BROTHERS_WAR;
const PROPAGANDA: &str = names::PROPAGANDA;
const GOBLIN: &str = names::RAGING_GOBLIN;
/// "You gain hexproof until your next turn."
const CALM: &str = names::BLOSSOMING_CALM;
const PLAINS: &str = names::PLAINS;
const MOUNTAIN: &str = names::MOUNTAIN;
const GROUND: &str = props::VANILLA.card;
const FLIER: &str = props::FLIER.card;
const WALKER: &str = props::PLANESWALKER.card;

const fn attacks(attacker: Player, defender: Player) -> Action {
    attacker.answers(
        DecisionKind::AttackTarget,
        Pick::Player {
            player: defender.seat(),
        },
    )
}

/// Three players, the second and the third of them with a creature. The
/// Saga gets its second lore counter on turn 4, P0's next, so its effect lasts through the turns of
/// P1 and P2.
const TABLE: Scenario = Scenario::setup()
    .seats(3)
    .at(4, P0, TurnStep::Upkeep)
    .library(P0, &[MOUNTAIN; 4])
    .library(P1, &[MOUNTAIN; 4])
    .library(P2, &[MOUNTAIN; 4])
    .permanents(P0, &[Permanent::new(WAR).counters(CounterKind::Lore, 1)])
    .battlefield(P1, &[GROUND])
    .battlefield(P2, &[FLIER]);

/// See [CR 508.1d], [CR 608.2b] and [CR 611.2c].
///
/// [CR 508.1d]: https://yawgatog.com/resources/magic-rules/#R5081d
/// [CR 608.2b]: https://yawgatog.com/resources/magic-rules/#R6082b
/// [CR 611.2c]: https://yawgatog.com/resources/magic-rules/#R6112c
const REQUIREMENTS: &[Scenario] = &[
    TABLE
        .titled("each chosen player's creatures must attack the other chosen player")
        .actions(&[
            advance_to(4, TurnStep::Draw),
            ME.passes(),
            ME.targets_player(Player(P1)),
            ME.targets_player(Player(P2)),
            Resolve,
            advance_to(5, TurnStep::BeginningOfCombat),
            Player(P1).passes(),
            // Neither staying home nor attacking P0 is allowed, so nothing is asked.
            Player(P2).answers(DecisionKind::Blocker, Pick::Done),
            advance_to(5, TurnStep::PostcombatMain),
            ME.life(20),
            Player(P2).life(18),
            advance_to(6, TurnStep::BeginningOfCombat),
            Player(P2).passes(),
            advance_to(6, TurnStep::PostcombatMain),
            ME.life(20),
            Player(P1).life(17),
        ]),
    TABLE
        .titled("a player who was not chosen may attack anyone or nobody")
        .battlefield(P0, &[GROUND])
        .actions(&[
            advance_to(4, TurnStep::Draw),
            ME.passes(),
            ME.targets_player(Player(P0)),
            ME.targets_player(Player(P1)),
            Resolve,
            advance_to(4, TurnStep::BeginningOfCombat),
            ME.passes(),
            THEM.answers(DecisionKind::Blocker, Pick::Done),
            advance_to(4, TurnStep::PostcombatMain),
            THEM.life(18),
            advance_to(5, TurnStep::PostcombatMain),
            ME.life(18),
            advance_to(6, TurnStep::BeginningOfCombat),
            Player(P2).passes(),
            Player(P2).deciding(DecisionKind::Attacker, 2),
            Player(P2).done_attacking(),
            advance_to(6, TurnStep::PostcombatMain),
            ME.life(18),
            THEM.life(18),
        ]),
    // See CR 611.2c: the effect is of no object, so it affects one that arrives after it began.
    TABLE
        .titled("a creature that arrives after the effect began must attack too")
        .interaction(&[GOBLIN])
        .battlefield(P1, &[MOUNTAIN])
        .hand(P1, &[GOBLIN])
        .actions(&[
            advance_to(4, TurnStep::Draw),
            ME.passes(),
            ME.targets_player(Player(P1)),
            ME.targets_player(Player(P2)),
            Resolve,
            advance_to(5, TurnStep::PrecombatMain),
            THEM.casts(GOBLIN),
            Resolve,
            advance_to(5, TurnStep::BeginningOfCombat),
            THEM.passes(),
            Player(P2).answers(DecisionKind::Blocker, Pick::Done),
            advance_to(5, TurnStep::PostcombatMain),
            Player(P2).life(19),
        ]),
    TABLE
        .titled("the effect ends as its controller's next turn begins")
        .battlefield(P0, &[GROUND])
        .actions(&[
            advance_to(4, TurnStep::Draw),
            ME.passes(),
            ME.targets_player(Player(P0)),
            ME.targets_player(Player(P2)),
            Resolve,
            advance_to(4, TurnStep::BeginningOfCombat),
            ME.passes(),
            Player(P2).answers(DecisionKind::Blocker, Pick::Done),
            advance_to(5, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.done_attacking(),
            advance_to(7, TurnStep::Draw),
            ME.passes(),
            // Chapter III, with no artifact to count.
            ME.targets_player(Player(P1)),
            ME.targets_player(Player(P2)),
            Resolve,
            advance_to(7, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.deciding(DecisionKind::Attacker, 2),
            ME.done_attacking(),
            advance_to(7, TurnStep::PostcombatMain),
            Player(P2).life(18),
        ]),
    // See CR 508.1d: a player is not required to pay a cost to attack, even to obey a requirement.
    TABLE
        .titled("a creature that would have to pay to attack the other player may stay home")
        .interaction(&[PROPAGANDA])
        .battlefield(P1, &[GROUND, MOUNTAIN, MOUNTAIN])
        .battlefield(P2, &[FLIER, PROPAGANDA])
        .actions(&[
            advance_to(4, TurnStep::Draw),
            ME.passes(),
            ME.targets_player(Player(P1)),
            ME.targets_player(Player(P2)),
            Resolve,
            advance_to(5, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.deciding(DecisionKind::Attacker, 2),
            THEM.done_attacking(),
            advance_to(5, TurnStep::PostcombatMain),
            Player(P2).life(20),
        ]),
    // See CR 608.2b: with one of the two an illegal target, there is no other player to attack.
    TABLE
        .titled("neither player's creatures must attack once one of the two is an illegal target")
        .interaction(&[CALM])
        .battlefield(P2, &[FLIER, PLAINS])
        .hand(P2, &[CALM])
        .actions(&[
            Player(P2).passes(),
            Player(P2).passes(),
            ME.targets_player(Player(P1)),
            ME.targets_player(Player(P2)),
            Player(P2).casts(CALM),
            Resolve,
            advance_to(5, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.deciding(DecisionKind::Attacker, 2),
            THEM.done_attacking(),
            advance_to(5, TurnStep::PostcombatMain),
            Player(P2).life(22),
        ]),
    TABLE
        .titled("the other player's planeswalker is not the other player")
        .battlefield(P1, &[GROUND])
        .battlefield(P2, &[WALKER])
        .actions(&[
            advance_to(4, TurnStep::Draw),
            ME.passes(),
            ME.targets_player(Player(P1)),
            ME.targets_player(Player(P2)),
            Resolve,
            advance_to(5, TurnStep::BeginningOfCombat),
            THEM.passes(),
            advance_to(5, TurnStep::PostcombatMain),
            Player(P2).life(18),
            Player(P2).has_loyalty(WALKER, 3),
        ]),
    // P1's creature may attack P2, who was chosen with the Saga's controller.
    TABLE
        .titled("a third player is free, and a chosen player attacks the Saga's controller")
        .battlefield(P0, &[WALKER])
        .actions(&[
            advance_to(4, TurnStep::Draw),
            ME.passes(),
            ME.targets_player(Player(P2)),
            ME.targets_player(Player(P0)),
            Resolve,
            advance_to(5, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.attacks_with(GROUND),
            attacks(THEM, Player(P2)),
            Player(P2).answers(DecisionKind::Blocker, Pick::Done),
            advance_to(6, TurnStep::BeginningOfCombat),
            Player(P2).passes(),
            advance_to(6, TurnStep::PostcombatMain),
            ME.life(17),
            ME.has_loyalty(WALKER, 3),
            Player(P2).life(18),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(WAR, REQUIREMENTS)];
