//! Splinter Twin cast on Pestermite, then the enchanted Pestermite copied again and again:
//! a loop that makes a hasty Pestermite token each iteration and wins only by the attack
//! after it. The agent holds Splinter Twin with Pestermite in play and the mana for Twin, so
//! it casts Twin and plays the loop to a win in the same turn.
//!
//! The opponent is at 20 life with a Pestermite of their own, a flier that can block one
//! token, so the loop needs enough tokens to get past it.

use vellum_cards::CARDS;
use vellum_cards::names::{MOUNTAIN, PESTERMITE, SPLINTER_TWIN};
use vellum_engine::{
    Decision, GameTable, Outcome, Replay, Scratch, Step, TurnStep, apply, next, observe,
};
use vellum_scenario::Live;
use vellum_scenario::prelude::*;
use vellum_search::{APP_OPPONENT, Agent, AgentDecision, GreedyAgent, LongSearch, Settings};

/// The seed of the agent's search.
const SEED: u64 = 7;

/// The engine steps the agent searches each decision with: far below the app's 30M, so the
/// test runs in seconds in a test build.
const WORK: u64 = 400_000;

/// Turn 3, the agent's precombat main phase: Pestermite and four Mountains in play, Splinter
/// Twin in hand, against an opponent at 20 life with one Pestermite.
fn scenario() -> Scenario {
    Scenario::new("Splinter Twin and Pestermite: win by the attack after the loop")
        .at(3, P0, TurnStep::PrecombatMain)
        .battlefield(P0, &[PESTERMITE, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .battlefield(P1, &[PESTERMITE])
        .hand(P0, &[SPLINTER_TWIN])
        .library(P0, &[MOUNTAIN; 10])
        .library(P1, &[MOUNTAIN; 10])
}

/// The game of `scenario` at the agent's first decision.
fn start(scenario: &Scenario) -> (Live, Decision) {
    let mut live = Live::new(&CARDS, scenario).unwrap();
    let Ok(Step::Decide(d)) = live.position(ME.passes()) else {
        panic!("no decision");
    };
    assert_eq!(d.decider, P0);
    (live, d)
}

/// With Splinter Twin in hand and Pestermite in play, the agent casts Twin, copies Pestermite
/// again and again, and wins by attacking in the same turn.
#[test]
fn the_agent_assembles_the_loop_and_wins_that_turn() {
    let (live, _) = start(&scenario());
    let t: &GameTable = live.table();
    let mut s = *live.state();
    let mut x = Scratch::new();
    let settings = Settings {
        family: APP_OPPONENT,
        work: WORK,
        threads: 1,
        miniature: None,
    };
    let mut agent = LongSearch::new(t, settings, SEED);
    let mut opponent = GreedyAgent::new(t);
    let mut asked = AgentDecision(0);
    let outcome = loop {
        match next(&mut s, t, &mut x, &mut Replay) {
            Step::Over(outcome) => break outcome,
            Step::Decide(d) => {
                assert_eq!(s.turn().number(), 3, "the turn ended without a win");
                let obs = observe(&s, t, &mut x, d.decider);
                let c = if d.decider == P0 {
                    agent.choose(obs, &d, asked.take())
                } else {
                    opponent.choose(obs, &d, AgentDecision(0))
                };
                apply(&mut s, t, &mut x, &mut Replay, c);
            }
        }
    };
    assert_eq!(outcome, Outcome::Win(P0));
}
