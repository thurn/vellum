//! Cost of proving a win at seat zero's first planning point in a ladder game.

use std::sync::Mutex;

use vellum_cli::game::{keyed_table, seat_seeds};
use vellum_cli::ladder::{PROXY, games_at_once};
use vellum_cli::match_log::game::Start;
use vellum_cli::{positions, progress, workers};
use vellum_engine::{
    DecisionKind, GameTable, Layout, Replay, Scratch, Seat, State, Step, TurnStep, apply, next,
    observe,
};
use vellum_search::prove::{ProveSettings, Prover};
use vellum_search::{Agent, AgentDecision, DEEP_SEARCHER, LongSearch, Settings};

use crate::common::TEST;

/// Both seats play the champion until seat zero has priority in its own main phase with
/// an empty stack. Deal the prover's world from the same stream as `LongSearch` would.
fn measure<L: Layout>(t: &GameTable, s: &mut State<L>, seed: u64) -> Option<u64> {
    let settings = Settings {
        family: DEEP_SEARCHER,
        work: PROXY,
        threads: 1,
        miniature: None,
    };
    let seeds = seat_seeds(seed);
    let mut agents = seeds.map(|seed| LongSearch::<L>::new(t, settings, seed));
    let mut asked = [AgentDecision(0); 2];
    let mut x = Scratch::new();
    while let Step::Decide(d) = next(s, t, &mut x, &mut Replay) {
        let i = d.decider.index();
        let at = asked[i].take();
        let obs = observe(s, t, &mut x, d.decider);
        if d.kind == DecisionKind::Priority
            && d.decider == Seat::P0
            && d.player == d.decider
            && obs.turn().active() == d.player
            && matches!(
                obs.turn().step(),
                TurnStep::PrecombatMain | TurnStep::PostcombatMain
            )
            && obs.stack().is_empty()
        {
            let world = obs.determinize(t, &mut at.rng(seeds[i]));
            let limits = ProveSettings {
                turns: 2,
                max_depth: 40,
                steps: 20_000_000,
            };
            let mut proof = Scratch::new();
            Prover::new(t, d.player, limits).prove(&world, &d, &mut proof)?;
            return Some(proof.counts.decision_work());
        }
        let c = agents[i].choose(obs, &d, at);
        apply(s, t, &mut x, &mut Replay, c);
    }
    None
}

#[test]
#[ignore = "needs the cached ladder set and a release build"]
fn prove_ladder_positions() {
    let dir = positions::default_dir().with_file_name("positions-doomsday");
    let set = positions::load(&dir).unwrap();
    let total = set.len();
    println!(
        "{total} positions, hash {:016x}",
        positions::hash(&set).unwrap()
    );
    let pending = Mutex::new(set.iter());
    let results = Mutex::new(Vec::new());
    std::thread::scope(|scope| {
        for _ in 0..games_at_once().min(total) {
            workers::spawn(scope, || {
                loop {
                    let Some((name, p)) = pending.lock().unwrap().next() else {
                        break;
                    };
                    let t = keyed_table(&TEST, &p.decks).unwrap();
                    assert!(t.has_win_goal(Seat::P0));
                    let steps = match Start::at(&t, &p.board, p.seed).unwrap() {
                        Start::Small(mut s) => measure(&t, &mut s, p.seed),
                        Start::Large(mut s) => measure(&t, &mut s, p.seed),
                    };
                    let mut done = results.lock().unwrap();
                    done.push(steps);
                    println!("{name} {steps:?}");
                    progress::report(&format!("{} of {total} positions", done.len()));
                }
            });
        }
    });
    let mut steps: Vec<_> = results
        .into_inner()
        .unwrap()
        .into_iter()
        .flatten()
        .collect();
    steps.sort_unstable();
    let n = steps.len();
    println!("proved {n} of {total}");
    if n > 0 {
        let median = u64::midpoint(steps[(n - 1) / 2], steps[n / 2]);
        let p90 = steps[(9 * n).div_ceil(10) - 1];
        println!("median {median}, p90 {p90}, maximum {}", steps[n - 1]);
    }
}
