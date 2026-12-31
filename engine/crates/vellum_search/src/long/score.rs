//! How a tree scores a new node and a finished game: rollouts, evaluations, and the discount
//! that makes a sooner win and a later loss worth more.

use super::family::Leaf;
use super::trace::Charges;
use super::{ROLLOUT_TEMPERATURE, SPEED_WEIGHT, TURN_DISCOUNT};
use crate::eval::{Values, evaluate, even, first_two, outcome_values, pair};
use crate::rollout::play::soft_rollout_capped;
use crate::rollout::{RolloutPolicy, Softmax};
use vellum_engine::rng::SplitMix64;
use vellum_engine::{
    GameTable, Layout, Outcome, Replay, Scratch, Seat, State, Step, next,
};

/// How a tree scores a new node, in a state of either layout: its kind of leaf, whether
/// speed is only a bonus ([`Options::bonus`]), the turn its first root was asked in, where
/// it charges the steps its scratch does not count, and the most steps a rollout takes before
/// the position is evaluated instead.
pub(super) struct Scoring<'a> {
    pub(super) leaf: Leaf,
    pub(super) bonus: bool,
    pub(super) origin: u16,
    pub(super) extra: &'a mut Charges,
    pub(super) cap: u64,
}

/// The engine steps a tree's scratch counted: the decisions it reached and settled.
pub(super) fn engine_steps<M: Layout>(x: &Scratch<M>) -> u64 {
    x.counts.decisions + x.counts.silent
}

impl Scoring<'_> {
    /// A new node's score for each player, from `s` just after its action, its rollouts
    /// drawn from `rng`.
    pub(super) fn score<M: Layout>(
        self,
        s: &mut State<M>,
        t: &GameTable,
        x: &mut Scratch<M>,
        policy: &RolloutPolicy,
        rng: &mut SplitMix64,
    ) -> Values {
        let mut soft = Softmax {
            rng,
            temperature: ROLLOUT_TEMPERATURE,
        };
        let turns = |s: &State<M>| s.elapsed_turns().saturating_sub(self.origin);
        let extra = self.extra;
        let cap = self.cap;
        // A rollout's outcome, or, where its turn or the cap cut it off, the evaluation of the
        // position it stopped at.
        let mut rollout = |s: &mut State<M>, x: &mut Scratch<M>, turn: u16| {
            let before = engine_steps(x);
            let outcome = soft_rollout_capped(s, t, x, policy, &mut soft, turn, cap);
            extra.rollout(engine_steps(x) - before);
            if let Some(outcome) = outcome {
                return value(outcome, s, turns(s), self.bonus);
            }
            extra.evaluation();
            discount(
                evaluate(s, t.format(), policy.values()),
                s,
                turns(s),
                self.bonus,
            )
        };
        match self.leaf {
            Leaf::Rollout => rollout(s, x, u16::MAX),
            Leaf::Cutoff { turns: cut } => {
                let turn = s.elapsed_turns().saturating_add(u16::from(cut));
                rollout(s, x, turn)
            }
            Leaf::Eval => match next(s, t, x, &mut Replay) {
                Step::Over(outcome) => value(outcome, s, turns(s), self.bonus),
                // A subgame's position is of another game than the leaves it is compared with:
                // play it out instead.
                Step::Decide(_) if s.in_subgame() => rollout(s, x, u16::MAX),
                Step::Decide(_) => {
                    extra.evaluation();
                    discount(
                        evaluate(s, t.format(), policy.values()),
                        s,
                        turns(s),
                        self.bonus,
                    )
                }
            },
        }
    }
}

/// A finished game's score for each player, `turns` turns after the tree's first root, `s`
/// being its end ([`outcome_values`]: a win 1, a loss 0, a draw or a stall an
/// even share), discounted toward an even game by [`TURN_DISCOUNT`] each turn (with `bonus`,
/// [`Options::bonus`], only [`SPEED_WEIGHT`] of it). A tree's game that runs out of `Small`'s
/// room is scored as it goes on in `Large` ([`crate::wide`]), so a stall here is one `Large`
/// could not play past either.
pub fn value<L: Layout>(outcome: Outcome, s: &State<L>, turns: u16, bonus: bool) -> Values {
    discount(outcome_values(outcome, s), s, turns, bonus)
}

/// Each player's score in `values`, discounted toward an even game at `s` for
/// `turns` turns ([`discounted`]): an evaluation as a finished game is, so the two compare on
/// one scale.
pub(super) fn discount<L: Layout>(values: Values, s: &State<L>, turns: u16, bonus: bool) -> Values {
    let players = s.players();
    if first_two(players) {
        // The second seat's score is what the first's leaves, as it was before games seated
        // more players, so that a game of two scores to the last bit as it did.
        return pair(discounted(values[0], turns, bonus));
    }
    discount_many(values, s, turns, bonus)
}

/// [`discount`] for a game of other players than the first two seats: each player toward
/// their [`even`] share.
#[cold]
#[inline(never)]
fn discount_many<L: Layout>(values: Values, s: &State<L>, turns: u16, bonus: bool) -> Values {
    let even = even(s);
    let mut out = [0.0; Seat::MAX];
    // Those with a share: the players still in the game, and the teammates of theirs who left.
    for p in s.seated().filter(|p| even[p.index()] > 0.0).in_seat_order() {
        let i = p.index();
        out[i] = discounted_toward(values[i], even[i], turns, bonus);
    }
    out
}

/// A score for the first seat of a game of two, `p0`, discounted toward an even game for
/// `turns` turns (with `bonus`, [`Options::bonus`], only [`SPEED_WEIGHT`] of it).
pub(super) fn discounted(p0: f64, turns: u16, bonus: bool) -> f64 {
    discounted_toward(p0, 0.5, turns, bonus)
}

/// A player's score `p` discounted toward `even`, an even game's score, for `turns` turns
/// (with `bonus`, [`Options::bonus`], only [`SPEED_WEIGHT`] of it).
fn discounted_toward(p: f64, even: f64, turns: u16, bonus: bool) -> f64 {
    if bonus {
        return speed_bonus(p, even, turns);
    }
    turn_discounted(p, even, turns)
}

/// `p` discounted toward `even` by [`TURN_DISCOUNT`] for each of `turns` turns.
fn turn_discounted(p: f64, even: f64, turns: u16) -> f64 {
    even + (p - even) * TURN_DISCOUNT.powi(i32::from(turns))
}

/// [`discounted_toward`] with [`Options::bonus`]: [`SPEED_WEIGHT`] of the score discounted,
/// the rest `p` itself. Out of line, so that a family without the option runs none of it.
#[inline(never)]
fn speed_bonus(p: f64, even: f64, turns: u16) -> f64 {
    SPEED_WEIGHT * turn_discounted(p, even, turns) + (1.0 - SPEED_WEIGHT) * p
}
