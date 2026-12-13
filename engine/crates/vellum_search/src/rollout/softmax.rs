//! Softmax rollouts: a candidate drawn with a weight of exp((score − best score) /
//! temperature).

use vellum_engine::rng::SplitMix64;
use vellum_engine::{Choice, Decision, Layout};

use super::scores::ScoreList;
use super::{Candidate, for_each};

/// Softmax rollouts for search: a candidate is drawn with a weight of exp((score − best
/// score) / temperature), so the greedy answer stays the likeliest and one a few points behind
/// it is played now and then. A greedy rollout is a fixed function of the position, so in a
/// world the search fully knows every rollout from a node replays one game and the tree
/// learns to exploit that one line; a drawn rollout is a distribution over games, as a world
/// it does not know is. A candidate scored `None` is never drawn while one has a score, nor
/// is one that ties an earlier candidate.
#[derive(Debug)]
pub struct Softmax<'r> {
    pub rng: &'r mut SplitMix64,
    /// In score points: a candidate this far behind the best is drawn 1/e as often.
    pub temperature: f64,
}

/// How many weights a draw keeps from its sum to its draw ([`Softmax::choose`]).
const KEPT: usize = 64;

impl Softmax<'_> {
    pub(super) fn choose<L: Layout>(
        &mut self,
        d: &Decision<L>,
        mut score: impl FnMut(Candidate<L>) -> Option<i32>,
    ) -> Choice {
        let mut scores = ScoreList::new();
        let mut top = i32::MIN;
        let mut consider = |_: usize, c: Candidate<L>| {
            let s = score(c);
            if let Some(s) = s {
                top = top.max(s);
            }
            scores.push(s);
        };
        for_each(d, &mut consider);
        if top == i32::MIN {
            return Choice(0);
        }
        // Equals are drawn as one, as the first of them: greedy plays the first of equals, and
        // the options it scores 0 (passing, a mana ability, a card it never casts) are not
        // alternatives to passing.
        let scores = scores.as_slice();
        let n = scores.len();
        let weight = |i: usize| match scores[i] {
            Some(s) if !scores[..i].contains(&Some(s)) => {
                crate::portable::exp(f64::from(s - top) / self.temperature)
            }
            _ => 0.0,
        };
        // Each weight is an `exp`, the most of a draw's cost, so the draw below reads the
        // first [`KEPT`] weights from the sum's pass rather than computing them again.
        let mut kept = [0.0f64; KEPT];
        let mut total = 0.0;
        for i in 0..n {
            let w = weight(i);
            if let Some(slot) = kept.get_mut(i) {
                *slot = w;
            }
            total += w;
        }
        // A uniform draw in [0, total), from the top 53 bits.
        let mut u = (self.rng.next_u64() >> 11) as f64 / (1u64 << 53) as f64 * total;
        let mut last = 0;
        for i in 0..n {
            let w = kept.get(i).copied().unwrap_or_else(|| weight(i));
            if w > 0.0 {
                last = i;
                if u < w {
                    return Choice(i as u16);
                }
                u -= w;
            }
        }
        // Rounding left the draw past the last weight.
        Choice(last as u16)
    }
}
