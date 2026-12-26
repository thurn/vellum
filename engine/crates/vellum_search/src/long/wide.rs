//! A tree's iteration that ran out of `Small`'s room, played again until it ran out and on in
//! `Large` ([`crate::wide`]).

use crate::trees::visit;
use crate::wide::{Rerun, charge, ran_out};

use super::{
    Choice, GameTable, Layout, RolloutPolicy, Scoring, SplitMix64, State, Tree, Values, value,
};

/// How to reproduce the iteration's starting state.
#[derive(Clone, Copy)]
pub(super) enum World {
    /// The tree's stream before dealing a fresh world.
    Resample(SplitMix64),
    /// The seed for random events in the tree's fixed world.
    Fixed(u64),
}

/// The world, the choices from the root and the stream before scoring the leaf.
pub(super) struct Again {
    world: World,
    pub(super) choices: [Choice; 256],
    pub(super) leaf: Option<SplitMix64>,
}

impl Again {
    pub(super) fn new(world: World) -> Self {
        Self {
            world,
            choices: [Choice(0); 256],
            leaf: None,
        }
    }
}

impl<L: Layout> Tree<L> {
    /// `value`, the score of an iteration that left its game at `s` after `depth` choices,
    /// unless the game ran out of `Small`'s room: then the score of the iteration played again
    /// in `Large` ([`Tree::widened_value`]).
    #[inline]
    pub(super) fn unless_wide(
        &mut self,
        t: &GameTable,
        policy: &RolloutPolicy,
        s: &State<L>,
        again: &Again,
        depth: usize,
        value: Values,
    ) -> Values {
        if ran_out(s) {
            self.widened_value(t, policy, again, depth).unwrap_or(value)
        } else {
            value
        }
    }

    /// The score of an iteration played again, if the tree's states are `Small`: from the same
    /// world, dealt again or the tree's fixed one, through the same first `depth` choices in
    /// `Small` and in `Large` from the engine call that ran out ([`Rerun`]), then scored in
    /// `Large` from the same stream as the leaf was, or from a fresh one where a step of the
    /// tree itself ran out.
    #[cold]
    #[inline(never)]
    fn widened_value(
        &mut self,
        t: &GameTable,
        policy: &RolloutPolicy,
        again: &Again,
        depth: usize,
    ) -> Option<Values> {
        let (world, choices, leaf) = (again.world, &again.choices[..depth], again.leaf);
        let world = match world {
            World::Resample(mut rng) => self.deal(t, &mut rng),
            World::Fixed(seed) => visit(&self.state, seed),
        };
        let mut game = Rerun::new(world, Some(&self.decision))?;
        for (depth, &c) in choices.iter().enumerate() {
            // The tree's step to its next decision, which reached it the first time and so
            // reaches it again.
            if depth > 0
                && let Some(outcome) = game.next(t)
            {
                let turns = self.turns_wide(game.elapsed_turns());
                let (s, x) = game.into_large(&mut self.x);
                charge(&mut self.x, &x);
                return Some(value(
                    outcome,
                    s.players(),
                    turns,
                    self.family.options.bonus,
                ));
            }
            game.apply(t, c);
            if depth == 0 {
                game.smart();
            }
        }
        let (mut s, mut x) = game.into_large(&mut self.x);
        let mut rng = leaf.unwrap_or_else(|| SplitMix64::new(self.rng.next_u64()));
        // If the walk in a fixed world ran out during `next`, scoring repeats
        // that call. Keep both streams, including any shuffle before the stall.
        let seed = rng.next_u64();
        if leaf.is_some() || self.resample {
            s.reseed(seed);
        }
        let scoring = Scoring {
            leaf: self.family.leaf,
            bonus: self.family.options.bonus,
            origin: self.origin,
            cap: self.rollout_room(super::engine_steps(&x)),
            extra: &mut self.extra,
        };
        let score = scoring.score(&mut s, t, &mut x, policy, &mut rng);
        charge(&mut self.x, &x);
        Some(score)
    }

    /// The turns from the tree's first root to a game `elapsed` turns in.
    fn turns_wide(&self, elapsed: u16) -> u16 {
        elapsed.saturating_sub(self.origin)
    }
}
