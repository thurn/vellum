//! Mutations of "can't be blocked by ...", "except by ..." and "by more than ...".

use vellum_card::{BlockedBy, Governed, Objects};

use super::{Neighbours, costs, leak, targets};

/// The neighbours of "can't be blocked by ...", "except by ..." and "by more than ...": the
/// other side of a filter, one more or one fewer blocker, and no blocker at all.
pub(super) fn blocked_by_neighbours(attackers: Objects, by: BlockedBy) -> Neighbours<Governed> {
    let with = |name: String, by| (name, Governed::BlockedBy { attackers, by });
    match by {
        BlockedBy::Matching(filter) => {
            let mut out = vec![with(
                "except by".to_owned(),
                BlockedBy::OnlyMatching(filter),
            )];
            out.extend(
                targets::filters_in(*filter, targets::Scope::Battlefield)
                    .into_iter()
                    .map(|(name, f)| with(name, BlockedBy::Matching(leak(f)))),
            );
            out
        }
        BlockedBy::OnlyMatching(filter) => {
            let mut out = vec![with("not by".to_owned(), BlockedBy::Matching(filter))];
            out.extend(
                targets::filters_in(*filter, targets::Scope::Battlefield)
                    .into_iter()
                    .map(|(name, f)| with(name, BlockedBy::OnlyMatching(leak(f)))),
            );
            out
        }
        // Without the piles, evasive against every creature the filter refuses.
        BlockedBy::OnlyMatchingOrInPile(filter) => {
            let mut out = vec![with("no pile".to_owned(), BlockedBy::OnlyMatching(filter))];
            out.extend(
                targets::filters_in(*filter, targets::Scope::Battlefield)
                    .into_iter()
                    .map(|(name, f)| with(name, BlockedBy::OnlyMatchingOrInPile(leak(f)))),
            );
            out
        }
        // The checker refuses fewer than two and more than none.
        BlockedBy::AtLeast(n) => costs::unsigned(n)
            .filter(|&n| n > 1)
            .map(|n| with(format!("at least {n} blockers"), BlockedBy::AtLeast(n)))
            .collect(),
        BlockedBy::AtMost(n) => costs::unsigned(n)
            .filter(|&n| n > 0)
            .map(|n| with(format!("at most {n} blockers"), BlockedBy::AtMost(n)))
            .collect(),
        // Evasive only against greater power or while it attacks another player, or always.
        BlockedBy::GreaterPower | BlockedBy::UnlessAttackingOwner => vec![(
            "can't be blocked".to_owned(),
            Governed::BeBlocked(attackers),
        )],
        // Any number of blockers obeys it, or none has to block and a second may not.
        BlockedBy::ExactlyOneIfAble => vec![
            (
                "must be blocked by any".to_owned(),
                Governed::MustBeBlocked(attackers),
            ),
            with("at most 1 blocker".to_owned(), BlockedBy::AtMost(1)),
        ],
        // One more or one fewer, or any number of blockers. The checker refuses fewer than two.
        BlockedBy::AtLeastIfAble(n) => costs::unsigned(n)
            .filter(|&n| n > 1)
            .map(|n| {
                with(
                    format!("must be blocked by {n} or more"),
                    BlockedBy::AtLeastIfAble(n),
                )
            })
            .chain([(
                "must be blocked by any".to_owned(),
                Governed::MustBeBlocked(attackers),
            )])
            .collect(),
        // Blocked by two of them, or by no creature.
        BlockedBy::AllDefendingCreatures => vec![
            with("at least 2 blockers".to_owned(), BlockedBy::AtLeast(2)),
            (
                "can't be blocked".to_owned(),
                Governed::BeBlocked(attackers),
            ),
        ],
        // Evasive against the other side of its power, or against every creature.
        BlockedBy::LesserPower => vec![
            with("greater power".to_owned(), BlockedBy::GreaterPower),
            (
                "can't be blocked".to_owned(),
                Governed::BeBlocked(attackers),
            ),
        ],
        // Compared with each attacker itself, or evasive against every creature.
        BlockedBy::SourceLesserPower => vec![
            with("the attacker's power".to_owned(), BlockedBy::LesserPower),
            (
                "can't be blocked".to_owned(),
                Governed::BeBlocked(attackers),
            ),
        ],
        // The landwalk of another quality, or evasive against every creature.
        BlockedBy::DefendingPlayerControls(filter) => {
            let mut out = vec![(
                "can't be blocked".to_owned(),
                Governed::BeBlocked(attackers),
            )];
            out.extend(
                targets::filters_in(*filter, targets::Scope::Battlefield)
                    .into_iter()
                    .map(|(name, f)| with(name, BlockedBy::DefendingPlayerControls(leak(f)))),
            );
            out
        }
    }
}
