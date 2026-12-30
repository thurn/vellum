//! Additional votes from static abilities ([`vellum_card::Governed::VotesAgain`] and
//! [`vellum_card::Governed::MayVoteAgain`]), and who chooses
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
    /// How many more votes than one `player` casts while voting, and how many more again they may
    /// cast or decline: one for each ability in force that says so of them, counting each token of a
    /// stack. The rules ask it as a vote begins, and a state dealt for one player asks it again to
    /// find whose each recorded secret vote is ([`crate::observation`]), so both must read the same
    /// answer. One load and a test in a game with no card that says so.
    #[inline]
    pub fn extra_votes(&self, t: &GameTable, player: Seat) -> (usize, usize) {
        let of_kind = t.rules_of(RuleKind::ExtraVotes);
        if of_kind.is_empty() || self.rules_for(player).common(of_kind).is_empty() {
            return (0, 0);
        }
        self.count_extra_votes(t, player)
    }

    /// [`State::extra_votes`] where some permanent says it of `player`.
    #[cold]
    #[inline(never)]
    fn count_extra_votes(&self, t: &GameTable, player: Seat) -> (usize, usize) {
        let (mut must, mut may) = (0_usize, 0_usize);
        for (slot, derived) in self.permanents_with_derived() {
            let copies = usize::try_from(self.multiplicity(slot)).unwrap_or(usize::MAX);
            for (_, ability) in self.abilities(t, slot) {
                let Some(rule) = ability.rule() else {
                    continue;
                };
                if ability.kind() != AbilityKind::Static
                    || !crate::filter::is_for(&rule.players, player, derived.controller)
                {
                    continue;
                }
                if matches!(rule.what, Governed::VotesAgain) {
                    must = must.saturating_add(copies);
                } else if matches!(rule.what, Governed::MayVoteAgain) {
                    may = may.saturating_add(copies);
                }
            }
        }
        (must, may)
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
