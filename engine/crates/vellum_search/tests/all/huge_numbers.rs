//! Games in [`Large`] whose creatures and planeswalkers start with more counters than an
//! `i32` holds, played by the expert and the rollout policy.
//!
//! The AI scores objects with `i32` and `i64` arithmetic on what the rules report, and
//! `Large` reports counts and power as 64-bit numbers. A rollout once overflowed when it
//! multiplied a planeswalker's loyalty by its weight (see `docs/bugs.md`), which panics in a
//! debug build. Random games of 60-card decks never reach such numbers, so here every game
//! starts past them, and any score that adds to or multiplies a value without saturating
//! panics the test.

use crate::common::pairing;
use vellum_engine::card::{FaceIx, Types};
use vellum_engine::state::CounterKind;
use vellum_engine::{
    GameTable, Large, LargeSlot, Profile, Replay, Scratch, Seat, State, Step, Zone, apply, next,
    observe,
};
use vellum_search::{Agent, AgentDecision, ExpertAgent, RolloutPolicy, rollout};

/// The counters each creature and planeswalker starts with: past `i32::MAX`, and far enough
/// below `i64::MAX` that the rules' own sums of them fit.
const HUGE: u64 = 1 << 40;

/// The most creatures and planeswalkers each player starts with.
const PERMANENTS: usize = 6;

/// The most decisions an expert game is played for: enough for several combats.
const DECISIONS: usize = 400;

/// Game `seed` of the test pairings dealt in `Large`, with up to [`PERMANENTS`] of each
/// player's creatures and planeswalkers moved from the library onto the battlefield, each
/// with [`HUGE`] +1/+1 counters, and a planeswalker with [`HUGE`] loyalty counters as well.
fn huge(seed: u64) -> (GameTable, State<Large>) {
    let t = pairing(seed);
    let mut s: State<Large> = State::deal(&t, seed, Profile::SMART).unwrap();
    for p in [Seat::P0, Seat::P1] {
        let big: Vec<LargeSlot> = s
            .library(p)
            .iter()
            .copied()
            .filter(|&slot| {
                let face = t.def(s.card_really_is(slot)).face(FaceIx::FRONT);
                face.types
                    .intersects(Types::CREATURE.union(Types::PLANESWALKER))
            })
            .take(PERMANENTS)
            .collect();
        for slot in big {
            s.board().place(slot, Zone::Battlefield).unwrap();
            let face = t.def(s.card_really_is(slot)).face(FaceIx::FRONT);
            let kinds: &[CounterKind] = if face.types.intersects(Types::PLANESWALKER) {
                &[CounterKind::PlusOne, CounterKind::Loyalty]
            } else {
                &[CounterKind::PlusOne]
            };
            for &kind in kinds {
                s.board().set_counters(slot, kind, HUGE).unwrap();
            }
        }
    }
    (t, s)
}

/// The rollout policy plays games with enormous power and loyalty to their end.
#[test]
fn the_rollout_policy_scores_enormous_power_and_loyalty() {
    for seed in 0..4 {
        let (t, mut s) = huge(seed);
        let mut x = Scratch::new();
        rollout(&mut s, &t, &mut x, &RolloutPolicy::new(&t));
    }
}

/// The expert, which values permanents with its own rules, plays games with enormous power
/// and loyalty for [`DECISIONS`] decisions or to their end.
#[test]
fn the_expert_scores_enormous_power_and_loyalty() {
    for seed in 0..4 {
        let (t, mut s) = huge(seed);
        let mut x = Scratch::new();
        let mut agents: [ExpertAgent<Large>; 2] = [
            ExpertAgent::new(&t, seed * 2),
            ExpertAgent::new(&t, seed * 2 + 1),
        ];
        let mut asked = [AgentDecision(0); 2];
        for _ in 0..DECISIONS {
            let Step::Decide(d) = next(&mut s, &t, &mut x, &mut Replay) else {
                break;
            };
            let i = d.decider.index();
            let c = agents[i].choose(observe(&s, &t, &mut x, d.decider), &d, asked[i].take());
            apply(&mut s, &t, &mut x, &mut Replay, c);
        }
    }
}
