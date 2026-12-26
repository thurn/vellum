//! Chance in a single fixed world of each search.

use vellum_cards::{CARDS, names};
use vellum_engine::state::CounterKind;
use vellum_engine::{
    Choice, GameTable, Opt, Profile, Replay, Scratch, Step, TurnStep, next, observe,
};
use vellum_scenario::{P0, P1, Permanent, Scenario, position};
use vellum_search::{Agent, AgentDecision, Budget, LongSearch, Mcts, Settings, Sight};

fn quick(t: &GameTable, seed: u64) -> Mcts {
    Mcts::new(
        t,
        Sight::Omniscient,
        Budget {
            iterations: 512,
            trees: 1,
            parallel: false,
        },
        seed,
    )
}

fn long(t: &GameTable, seed: u64) -> LongSearch {
    LongSearch::new(
        t,
        Settings {
            family: "pimc1/omniscient/rollout/tuned".parse().unwrap(),
            work: 30_000,
            threads: 1,
            miniature: None,
        },
        seed,
    )
}

/// Flame Rift draws the game. Passing wins unless the opponent wins both flips
/// on upkeep, draws their last card and leaves us to draw from an empty library.
fn prefer_two_flips<A: Agent>(new: fn(&GameTable, u64) -> A, board: &'static [Permanent]) {
    let scenario = Scenario::new("Two Mana Crypt triggers before the last draw")
        .at(5, P0, TurnStep::PostcombatMain)
        .life(P0, 3)
        .life(P1, 3)
        .hand(P0, &[names::FLAME_RIFT])
        .library(P0, &[])
        .battlefield(P0, &[names::MOUNTAIN; 2])
        .permanents(P1, board)
        .library(P1, &[names::ISLAND]);
    let (t, mut s) = position(&CARDS, &scenario).unwrap();
    s.set_profile(Profile::SMART);
    let mut x = Scratch::new();
    let Step::Decide(d) = next(&mut s, &t, &mut x, &mut Replay) else {
        panic!("expected priority")
    };
    assert_eq!(d.len(), 2);
    assert_eq!(d.candidates.option(Choice(0)), Some(Opt::Pass));
    assert!(matches!(
        d.candidates.option(Choice(1)),
        Some(Opt::Cast { .. })
    ));
    for seed in 0..20 {
        let mut agent = new(&t, seed);
        let chosen = agent.choose(observe(&s, &t, &mut x, P0), &d, AgentDecision(0));
        let search = agent.last_search().unwrap();
        assert_eq!(chosen, Choice(0), "seed {seed}: {search:?}");
        // One fixed tree should see both wins and losses on this same line.
        // The win probability is 3/4. LongSearch also discounts for turns.
        let pass = search.means[0].unwrap();
        assert!((0.6..0.9).contains(&pass), "seed {seed}: {search:?}");
    }
}

const CRYPT: Permanent = Permanent::new(names::MANA_CRYPT);
const TWO_CRYPTS: &[Permanent] = &[CRYPT; 2];

#[test]
fn mcts_prices_both_flip_results() {
    prefer_two_flips(quick, TWO_CRYPTS);
}

#[test]
fn long_search_prices_both_flip_results() {
    prefer_two_flips(long, TWO_CRYPTS);
}

/// Only the quarter of visits where the opponent survives both flips reach
/// the draw. The Oak grows from 126/127 to 128/129 there, beyond Small's
/// capacity. Flipping again on replay would make passing win 15 times in 16.
#[test]
fn widening_after_the_flips_keeps_their_results() {
    const BOARD: &[Permanent] = &[
        CRYPT,
        CRYPT,
        Permanent::new(names::BURLFIST_OAK).counters(CounterKind::PlusOne, 124),
    ];
    prefer_two_flips(quick, BOARD);
    prefer_two_flips(long, BOARD);
}

/// With damage, the next land choice is the opponent's (two lands to pick
/// from). With cards drawn, we can play our one land before the opponent
/// draws from an empty library. The tree must handle both sets of candidates.
#[test]
fn mcts_handles_a_different_decision_after_a_flip() {
    let scenario = Scenario::new("A different land drop after Winter Sky")
        .at(5, P0, TurnStep::PostcombatMain)
        .hand(P0, &[names::WINTER_SKY])
        .battlefield(P0, &[names::MOUNTAIN])
        .library(P0, &[names::FOREST])
        .life(P0, 3)
        .battlefield(P1, &[names::GRIZZLY_BEARS])
        .hand(P1, &[names::ISLAND])
        .library(P1, &[names::PLAINS]);
    let (t, mut s) = position(&CARDS, &scenario).unwrap();
    s.set_profile(Profile::SMART);
    let mut x = Scratch::new();
    let Step::Decide(d) = next(&mut s, &t, &mut x, &mut Replay) else {
        panic!("expected priority")
    };
    for seed in 0..8 {
        let mut agent = quick(&t, seed);
        agent.choose(observe(&s, &t, &mut x, P0), &d, AgentDecision(0));
        let search = agent.last_search().unwrap();
        let cast = search.means[1].unwrap();
        assert!((0.2..0.8).contains(&cast), "seed {seed}: {search:?}");
    }
}
