//! Additional votes from static abilities ([`vellum_card::Governed::MayVoteAgain`]), and who chooses
//! how the players vote ([`vellum_card::Governed::ChooseVotes`]). The rules module that has the
//! players vote says when the votes are cast.
//!
//! Implements: none. Reads rule changes about votes.

use vellum_card::{AbilityKind, Governed};

use super::RuleKind;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::State;
use crate::table::GameTable;

impl<L: Layout> State<L> {
    /// How many more votes than one `player` may cast while voting: one for each ability in force
    /// that says so of them, counting each token of a stack. The rules ask it as a vote begins, and
    /// a state dealt for one player asks it again to find whose each recorded secret vote is
    /// ([`crate::observation`]), so both must read the same answer. One load and a test in a game
    /// with no card that says so.
    #[inline]
    pub fn extra_votes(&self, t: &GameTable, player: Seat) -> usize {
        let of_kind = t.rules_of(RuleKind::MayVoteAgain);
        if of_kind.is_empty() || self.rules_for(player).common(of_kind).is_empty() {
            return 0;
        }
        self.count_extra_votes(t, player)
    }

    /// [`State::extra_votes`] where some permanent says it of `player`.
    #[cold]
    #[inline(never)]
    fn count_extra_votes(&self, t: &GameTable, player: Seat) -> usize {
        let mut votes = 0_usize;
        for (slot, derived) in self.permanents_with_derived() {
            let makes = |ability: &vellum_card::Ability| {
                ability.kind() == AbilityKind::Static
                    && ability.rule().is_some_and(|rule| {
                        matches!(rule.what, Governed::MayVoteAgain)
                            && crate::filter::is_for(&rule.players, player, derived.controller)
                    })
            };
            let made = (self.abilities(t, slot)).filter(|(_, ability)| makes(ability));
            let copies = usize::try_from(self.multiplicity(slot)).unwrap_or(usize::MAX);
            votes = votes.saturating_add(made.count().saturating_mul(copies));
        }
        votes
    }

    /// The player who chooses how each player votes, or `None` while each voter does: "You choose how
    /// each player votes this turn." Of several effects that say so the one that began last is
    /// obeyed (see CR 613.11). One whose player has left the game is not (see CR 800.4a). The rules ask it as a vote
    /// begins, and a state dealt for one player asks it again to find who gave each recorded answer
    /// of a secret vote ([`crate::observation`]). One load and a test in a game with no card that
    /// says so.
    #[inline]
    pub fn chooser_of_votes(&self, t: &GameTable) -> Option<Seat> {
        let of_kind = t.rules_of(RuleKind::ChoosesVotes);
        if of_kind.is_empty() {
            return None;
        }
        self.latest_player_of_rule(of_kind)
            .filter(|&player| self.players().contains(player))
    }
}
