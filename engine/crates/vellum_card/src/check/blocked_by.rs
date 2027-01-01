//! The check of which creatures may block an attacker, and how many ([`BlockedBy`]).

use super::{Checked, Malformed, Scope};
use crate::continuous::BlockedBy;

impl Scope<'_> {
    /// "Except by one or more creatures" and "by more than no creatures" say nothing and "can't
    /// be blocked" ([`crate::Governed::BeBlocked`]): the blocker count reads neither.
    pub(super) const fn blocked_by(self, by: BlockedBy) -> Checked {
        // The rules read the color or the player from the effect that began with it.
        if by.remembers_a_choice() && matches!(self.ability.kind(), crate::AbilityKind::Static) {
            return Err(Malformed::NotYet(
                "a static \"can't be blocked by creatures of the chosen color\" or \"the chosen player controls\"",
            ));
        }
        // The power is that of the permanent with the ability, which an effect does not remember.
        if matches!(by, BlockedBy::SourceLesserPower)
            && !matches!(self.ability.kind(), crate::AbilityKind::Static)
        {
            return Err(Malformed::NotYet(
                "\"creatures with power less than this creature's power can't block\" of a resolving effect",
            ));
        }
        // The labels are given by the resolution that starts the effect.
        if matches!(by, BlockedBy::OnlyMatchingOrInPile(_))
            && matches!(self.ability.kind(), crate::AbilityKind::Static)
        {
            return Err(Malformed::NotYet(
                "a static \"can't be blocked except by creatures in a pile with the chosen label\"",
            ));
        }
        match by {
            // One blocker is "must be blocked if able" ([`crate::Governed::MustBeBlocked`]).
            BlockedBy::AtLeast(0 | 1) | BlockedBy::AtMost(0) | BlockedBy::AtLeastIfAble(0 | 1) => {
                Err(Malformed::BlockedBy)
            }
            BlockedBy::Matching(filter)
            | BlockedBy::OnlyMatching(filter)
            | BlockedBy::OnlyMatchingOrInPile(filter)
            | BlockedBy::DefendingPlayerControls(filter) => self.evaluated_filter(filter),
            BlockedBy::AtLeast(_)
            | BlockedBy::AtMost(_)
            | BlockedBy::GreaterPower
            | BlockedBy::LesserPower
            | BlockedBy::SourceLesserPower
            | BlockedBy::AllDefendingCreatures
            | BlockedBy::UnlessAttackingOwner
            | BlockedBy::ExactlyOneIfAble
            | BlockedBy::AtLeastIfAble(_) => Ok(()),
        }
    }
}
