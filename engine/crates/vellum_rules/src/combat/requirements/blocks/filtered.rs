//! One required blocker from a set (see CR 509.1c).
//!
//! Implements: none. Part of the declaration search in `combat::requirements`.

use super::{BlockBoard, BlockPair, best_block};
use crate::layout::Layout;
use crate::state::State;
use crate::table::GameTable;

impl<L: Layout> BlockBoard<L> {
    /// "The maximum possible number of requirements that could be obeyed without disobeying
    /// any restrictions" (see CR 509.1c) is the best score over choices of one representative
    /// per set. Any declaration that satisfies a set has such a representative. Counting
    /// just that pair gives it one point even when two members block. No pair is forced.
    #[cold]
    pub(super) fn best_grouped(
        &self,
        s: &State<L>,
        t: &GameTable,
        extra: Option<BlockPair<L::Slot>>,
        goal: Option<u32>,
    ) -> Option<u32> {
        let mut pairs = self.pairs.clone();
        let mut choices: Vec<Choice<L::Slot>> = Vec::new();
        for &(attacker, candidates) in &self.groups {
            let mut members = Vec::new();
            for &b in s.battlefield() {
                if !candidates.contains(b) {
                    continue;
                }
                let object = s.object(b);
                if object.blocks(attacker) || extra == Some((b, attacker)) {
                    members.clear();
                    members.push(b);
                    break;
                }
                if !object.is_tapped()
                    && !self.barred.contains(b)
                    && !crate::continuous::rule_change::cant_block(s, t, b)
                    && super::can_block_restricted(s, t, b, attacker)
                {
                    members.push(b);
                }
            }
            if !members.is_empty() {
                // Identical requirements may all use the same witness. They still count
                // separately when the blocker has another requirement elsewhere.
                if let Some(choice) = choices
                    .iter_mut()
                    .find(|c| c.attacker == attacker && c.members == members)
                {
                    choice.weight += 1;
                } else {
                    choices.push(Choice {
                        attacker,
                        members,
                        index: 0,
                        weight: 1,
                    });
                }
            }
        }
        let mut best = None;
        loop {
            pairs.truncate(self.pairs.len());
            for choice in &choices {
                pairs.extend(std::iter::repeat_n(
                    (choice.members[choice.index], choice.attacker),
                    choice.weight,
                ));
            }
            best = best.max(best_block(self, s, t, extra, goal, &pairs));
            if goal.is_some() && best >= goal || !choices.iter_mut().any(Choice::advance) {
                return best;
            }
        }
    }
}

/// One choice per distinct set. Carry to the next set after the last member.
struct Choice<S> {
    attacker: S,
    members: Vec<S>,
    index: usize,
    weight: usize,
}

impl<S> Choice<S> {
    fn advance(&mut self) -> bool {
        self.index = (self.index + 1) % self.members.len();
        self.index != 0
    }
}
