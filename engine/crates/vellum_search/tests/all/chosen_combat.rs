//! Playouts of a combat that another player declares: Master Warcraft's caster chooses which of the
//! active player's creatures attack, and who blocks what. Each playout goes on to the next turn.

use vellum_cards::{CARDS, names};
use vellum_engine::{DecisionKind, Scratch, TurnStep};
use vellum_scenario::prelude::{ME, THEM, advance_to};
use vellum_scenario::{Action, P0, P1, Scenario};
use vellum_search::{RolloutPolicy, rollout_to};

/// P0 casts Master Warcraft in P1's upkeep. With Propaganda, P1's creatures attack only for {2}
/// each, so P1 is asked whether to pay for the attack P0 chose.
const BOARDS: [Scenario; 2] = [
    board(
        "a playout of an attack that the opponent chose",
        &[BEARS, PLAINS, PLAINS, PLAINS, PLAINS],
    ),
    board(
        "a playout of an attack at a cost that the opponent chose",
        &[BEARS, PLAINS, PLAINS, PLAINS, PLAINS, names::PROPAGANDA],
    ),
];

const BEARS: &str = names::GRIZZLY_BEARS;
const PLAINS: &str = names::PLAINS;

const ACTIONS: &[Action] = &[
    ME.casts(names::MASTER_WARCRAFT),
    advance_to(2, TurnStep::BeginningOfCombat),
    THEM.passes(),
    ME.done_attacking(),
];

const fn board(name: &'static str, casters: &'static [&'static str]) -> Scenario {
    Scenario::new(name)
        .battlefield(P0, casters)
        .battlefield(
            P1,
            &[
                BEARS,
                names::WETLAND_SAMBAR,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
            ],
        )
        .hand(P0, &[names::MASTER_WARCRAFT])
        .library(P0, &[PLAINS; 5])
        .library(P1, &[PLAINS; 5])
        .at(2, P1, TurnStep::Upkeep)
        .actions(ACTIONS)
}

#[test]
fn a_playout_goes_on_past_a_combat_the_opponent_declares() {
    for board in &BOARDS {
        let mut reached = false;
        vellum_scenario::visit(&CARDS, board, |t, s, d| {
            if d.kind != DecisionKind::Attacker {
                return;
            }
            assert_ne!(d.player, d.decider);
            reached = true;
            let policy = RolloutPolicy::new(t);
            let mut played = *s;
            let ended = rollout_to(&mut played, t, &mut Scratch::new(), &policy, 3);
            assert!(ended.is_some() || played.turn().number() >= 3);
        })
        .unwrap_or_else(|e| panic!("{e}"));
        assert!(reached, "{}: no attack to choose", board.name);
    }
}
