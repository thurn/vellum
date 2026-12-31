//! The threat check: whether an opponent's spell or ability on the stack, or the opponent's
//! end step, leads to a win the prover can show for that opponent, and which of the player's
//! own casts and activations stops it.
//!
//! The check deals worlds from the player's observation, so it uses no card the player could
//! not know. In each world the player passes and every decision but the opponent's own is
//! answered with a pass, until the opponent has a choice to make (picking a Doomsday pile, say,
//! or their next priority). The prover then looks for a win for the opponent from there. When
//! enough worlds prove one, each of the player's candidate answers is tried in the proving world
//! whose proof cost least, and the first after which the prover's search ends without a win is
//! the answer. A search that its budget or the world's capacity stops is no answer: it did not
//! show there is no win.
//!
//! All the work is counted in engine steps, in the caller's `Scratch::counts`.

use vellum_engine::rng::SplitMix64;
use vellum_engine::{
    Choice, Decision, DecisionKind, GameTable, Layout, Observation, Opt, Outcome, Replay, Scratch,
    Seat, StallReason, State, Step, apply, next,
};

use super::search::passive;
use super::{ProveSettings, Prover};

/// How the threat check looks.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ThreatSettings {
    /// The worlds dealt from the observation.
    pub(crate) worlds: usize,
    /// How many of them must prove a win for the opponent before an answer is looked for.
    pub(crate) proven: usize,
    /// The most candidate answers tried.
    pub(crate) answers: usize,
    /// The prover's settings for the opponent: its `steps` are the whole check's budget,
    /// half for the worlds and half for the answers.
    pub(crate) prove: ProveSettings,
}

/// The most decisions played forward from one answer to the opponent's next choice, so that
/// a game that never gives the opponent one ends the trial.
const FORWARD_LIMIT: usize = 2_000;

/// The threat check at `d`, a priority decision of `me` in `obs`, against `opponent`.
/// `answers` gives the candidates of `d` to try, in the order to try them; it is asked only
/// once enough worlds prove a win. `follow` answers the
/// player's own decisions after an answer and before the opponent's next choice (a target, a
/// cost), given the world and the decision; the player's own priority there is a pass.
///
/// The answer after which no world proves a win for the opponent, or none when fewer than
/// `settings.proven` worlds prove one or no answer stops it.
#[allow(clippy::too_many_arguments)]
pub(crate) fn counter<L: Layout>(
    t: &GameTable,
    me: Seat,
    opponent: Seat,
    obs: Observation<'_, L>,
    d: &Decision<L>,
    rng: &mut SplitMix64,
    settings: ThreatSettings,
    answers: impl FnOnce() -> Vec<Choice>,
    mut follow: impl FnMut(&State<L>, &Decision<L>) -> Choice,
    x: &mut Scratch<L>,
) -> Option<Choice> {
    let budget = settings.prove.steps;
    let start = x.counts.decision_work();
    let spent = |x: &Scratch<L>| x.counts.decision_work().saturating_sub(start);
    let mut prover = Prover::new(t, opponent, settings.prove);
    // The proving world whose proof cost least, and that cost.
    let mut cheapest: Option<(State<L>, u64)> = None;
    let mut wins = 0;
    for i in 0..settings.worlds {
        // Playing on to the opponent's choice is paid from the same budget as the proofs.
        if spent(x) >= budget / 2 {
            break;
        }
        let world = obs.determinize(t, rng);
        let mut ahead = world.clone();
        x.counts.copied();
        let before = spent(x);
        let won = match forward(t, me, opponent, &mut ahead, passive(d), &mut follow, x) {
            Ahead::Won => true,
            Ahead::Safe | Ahead::Unknown => false,
            Ahead::Choice(od) => {
                // Half the budget is the worlds', and each world gets an even share of what
                // the worlds before it left.
                let left = (budget / 2).saturating_sub(spent(x));
                prover.settings.steps = left / (settings.worlds - i) as u64;
                prover.prove(&ahead, &od, x).is_some()
            }
        };
        if won {
            wins += 1;
            let cost = spent(x) - before;
            if cheapest.as_ref().is_none_or(|&(_, c)| cost < c) {
                cheapest = Some((world, cost));
            }
        }
    }
    if wins < settings.proven {
        return None;
    }
    let (world, _) = cheapest?;
    let answers = answers();
    let tries = settings.answers.min(answers.len());
    for (i, &c) in answers.iter().take(tries).enumerate() {
        if spent(x) >= budget {
            break;
        }
        let mut ahead = world.clone();
        x.counts.copied();
        let stopped = match forward(t, me, opponent, &mut ahead, c, &mut follow, x) {
            Ahead::Won | Ahead::Unknown => false,
            Ahead::Safe => true,
            Ahead::Choice(od) => {
                prover.settings.steps = budget.saturating_sub(spent(x)) / (tries - i) as u64;
                // A search that the budget or the world's capacity ended before it was done
                // shows no win, but does not show that there is none.
                prover.prove(&ahead, &od, x).is_none() && prover.exhausted()
            }
        };
        if stopped {
            return Some(c);
        }
    }
    None
}

/// Where playing on from an answer reached.
enum Ahead<L: Layout> {
    /// The opponent won without making a choice.
    Won,
    /// The game ended another way: a draw, or a win for someone else.
    Safe,
    /// The engine stalled, the world ran out of room, or the game went on too long without a
    /// choice of the opponent's: it shows neither a win nor that there is none.
    Unknown,
    /// The opponent's first decision with more than one candidate.
    Choice(Decision<L>),
}

/// Applies `c` on `s` and plays on until `opponent` has a decision with more than one
/// candidate. `me`'s priority is a pass and its other decisions are `follow`'s; anyone
/// else's decision is a pass where one is offered.
fn forward<L: Layout>(
    t: &GameTable,
    me: Seat,
    opponent: Seat,
    s: &mut State<L>,
    c: Choice,
    follow: &mut impl FnMut(&State<L>, &Decision<L>) -> Choice,
    x: &mut Scratch<L>,
) -> Ahead<L> {
    let mut c = c;
    for _ in 0..FORWARD_LIMIT {
        apply(s, t, x, &mut Replay, c);
        let step = next(s, t, x, &mut Replay);
        // Nobody reads the copy's events.
        x.events.drain_tagged().for_each(drop);
        if s.outcome() == Some(Outcome::Stalled(StallReason::Capacity)) {
            return Ahead::Unknown;
        }
        let d = match step {
            Step::Over(Outcome::Win(winner)) if s.team(opponent).contains(winner) => {
                return Ahead::Won;
            }
            Step::Over(Outcome::Stalled(_)) => return Ahead::Unknown,
            Step::Over(_) => return Ahead::Safe,
            Step::Decide(d) => d,
        };
        c = if d.decider == opponent && d.len() > 1 {
            return Ahead::Choice(d);
        } else if d.decider == me && d.kind != DecisionKind::Priority && d.len() > 1 {
            follow(s, &d)
        } else {
            passive(&d)
        };
    }
    Ahead::Unknown
}

/// Whether candidate `c` of `d` is one the check tries as an answer: a cast or an activation.
pub(crate) fn is_answer<L: Layout>(d: &Decision<L>, c: Choice) -> bool {
    matches!(
        d.candidates.option(c),
        Some(Opt::Cast { .. } | Opt::Activate { .. })
    )
}
