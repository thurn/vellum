//! Kiki-Jiki, Mirror Breaker with Pestermite: a loop that makes a hasty Pestermite token each
//! iteration and wins only by the attack after it. The agents' trial of the loop plays its
//! iterations and then that attack (`Finish::AttackWithAll`), so an agent proposes the loop
//! with the smallest count that wins, and plays it to a win in the turn it assembles it.
//!
//! The opponent is at 20 life with a Pestermite of their own, a flier that can block one
//! token. Eight tokens deal 14 damage past it and sixteen deal 30, so 16 is the smallest
//! winning count of the series 1, 2, 4 and so on.

use vellum_cards::CARDS;
use vellum_cards::names::{ISLAND, KIKI_JIKI_MIRROR_BREAKER, PESTERMITE};
use vellum_engine::card::ShortcutDef;
use vellum_engine::{
    Decision, GameTable, Outcome, Replay, Scratch, Step, TurnStep, apply, next, observe,
};
use vellum_scenario::Live;
use vellum_scenario::prelude::*;
use vellum_search::shortcut::{self, Proposal};
use vellum_search::{APP_OPPONENT, Agent, AgentDecision, GreedyAgent, LongSearch, Settings};

/// The seed of the agent's search.
const SEED: u64 = 7;

/// The engine steps the agent searches each decision with: far below the app's 30M, so the
/// test runs in seconds in a test build.
const WORK: u64 = 400_000;

/// Turn 3, the agent's precombat main phase: Kiki-Jiki and three Islands in play, Pestermite
/// in play or in hand (`placed`), against an opponent at 20 life with one Pestermite.
fn scenario(placed: bool) -> Scenario {
    let mine: &[&str] = if placed {
        &[KIKI_JIKI_MIRROR_BREAKER, PESTERMITE, ISLAND, ISLAND, ISLAND]
    } else {
        &[KIKI_JIKI_MIRROR_BREAKER, ISLAND, ISLAND, ISLAND]
    };
    let scenario = Scenario::new("Kiki-Jiki and Pestermite: win by the attack after the loop")
        .at(3, P0, TurnStep::PrecombatMain)
        .battlefield(P0, mine)
        .battlefield(P1, &[PESTERMITE])
        .library(P0, &[ISLAND; 10])
        .library(P1, &[ISLAND; 10]);
    if placed {
        scenario
    } else {
        scenario.hand(P0, &[PESTERMITE])
    }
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

/// With both pieces in play, `propose` offers the Kiki-Jiki loop with 16 iterations: the
/// smallest count of the series whose tokens, attacking past the one blocker, win this turn.
#[test]
fn propose_names_the_smallest_count_that_wins_by_attacking() {
    let (live, d) = start(&scenario(true));
    let kept: Vec<&'static ShortcutDef> = live.table().shortcuts().collect();
    let mut x = Scratch::new();
    let proposal = shortcut::propose(live.table(), live.state(), &d, P0, &kept, &mut x)
        .expect("the loop wins by attacking");
    assert_eq!(kept[proposal.shortcut].card, KIKI_JIKI_MIRROR_BREAKER);
    assert_eq!(
        proposal,
        Proposal {
            shortcut: proposal.shortcut,
            count: Some(16),
            picks: Vec::new(),
            opponent: None,
        }
    );
    assert!(x.counts.decision_work() > 0, "the trial's work is counted");
}

/// The table counts a loop that wins by the attack after it as a way to win.
#[test]
fn a_loop_that_wins_by_attacking_is_a_win_goal() {
    let (live, _) = start(&scenario(true));
    assert!(live.table().has_win_goal(P0));
}

/// Past combat, the loop's tokens can't attack this turn, so `propose` offers nothing.
#[test]
fn propose_offers_nothing_after_combat() {
    let scenario = scenario(true).at(3, P0, TurnStep::PostcombatMain);
    let (live, d) = start(&scenario);
    let kept: Vec<&'static ShortcutDef> = live.table().shortcuts().collect();
    let proposal = shortcut::propose(
        live.table(),
        live.state(),
        &d,
        P0,
        &kept,
        &mut Scratch::new(),
    );
    assert_eq!(proposal, None);
}

/// With Kiki-Jiki in play and Pestermite in hand, the agent casts Pestermite, copies it again
/// and again, and wins by attacking in the same turn.
#[test]
fn the_agent_assembles_the_loop_and_wins_that_turn() {
    let (live, _) = start(&scenario(false));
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
