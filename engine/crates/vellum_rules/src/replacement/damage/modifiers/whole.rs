//! The effects that leave none of the damage: one that prevents all of it, or one that does
//! something else in place of it.
//!
//! Implements: none. Picks among the effects that its parent module gathers.

use super::super::{Candidate, Change, Damage, shield_follows};
use crate::card::Rewrite;
use crate::ids::Seat;
use crate::layout::Layout;
use vellum_kernel::UnsignedNumber as _;

/// What `rewrite` does to the damage, if it prevents all of it, puts counters instead of it, halves
/// it or takes from it: what depends on nothing but the rewrite.
pub(super) fn change(rewrite: Rewrite) -> Option<Change> {
    if let Rewrite::AsCounters(kind) = rewrite {
        Some(Change::AsCounters { kind })
    } else if let Rewrite::AsCountersOnThis(kind) = rewrite {
        Some(Change::AsCountersOnThis { kind })
    } else if let Rewrite::Minus(n) = rewrite {
        Some(Change::Less(n.into()))
    } else if matches!(
        rewrite,
        Rewrite::PreventHalfRoundedUp | Rewrite::HalveRoundedDown
    ) {
        Some(Change::Half {
            prevents: rewrite == Rewrite::PreventHalfRoundedUp,
        })
    } else {
        (rewrite == Rewrite::PreventAll).then_some(Change::PreventAll)
    }
}

/// What `rewrite` does to the damage, if it puts one counter on its permanent, has the permanent that
/// would be dealt the damage shuffled away or has two players draw, as well as preventing all of the
/// damage where that is `preventable`.
pub(super) fn beside_prevention(rewrite: Rewrite, preventable: bool) -> Option<Change> {
    let prevents = preventable;
    if let Rewrite::PreventAndPutCounter(kind) = rewrite {
        Some(Change::PreventForCounter { kind, prevents })
    } else if rewrite == Rewrite::PreventAndShuffleIntoLibrary {
        Some(Change::PreventForShuffle { prevents })
    } else {
        (rewrite == Rewrite::PreventAndBothDrawHalf).then_some(Change::PreventForDraw { prevents })
    }
}

/// The effect of `found` that prevents all of `p` and would be applied first: one that is not used
/// up, before a shield, and a shield before a shield counter.
pub(super) fn prevention<L: Layout>(
    found: &(impl Iterator<Item = Candidate<L::Slot>> + Clone),
    p: &Damage<L>,
) -> Option<Candidate<L::Slot>> {
    let counter = Change::ShieldCounter { prevents: true };
    let all = |n: u32| p.amount.to_u64() <= n.into();
    let first = |test: &dyn Fn(Change) -> bool| found.clone().find(|c| test(c.change));
    first(&|c| c == Change::PreventAll || (c == counter && p.shielded))
        .or_else(|| {
            first(&|c| matches!(c, Change::PreventEach(n) | Change::PreventOfSource(n) if all(n)))
        })
        .or_else(|| first(&|c| matches!(c, Change::MayPreventEach(n) if all(n))))
        .or_else(|| first(&|c| c == Change::PreventNextTime))
        .or_else(|| first(&|c| c == counter))
}

/// The effect of `found` that leaves none of `p` without using up a shield, and that `affected`,
/// the player who chooses the order, may want only to keep one: counters or a destruction instead of
/// the damage, a prevention that gives another player life, or half of 1 damage or a subtraction of
/// all of it, which is none.
pub(super) fn instead<L: Layout>(
    found: &(impl Iterator<Item = Candidate<L::Slot>> + Clone),
    p: &Damage<L>,
    affected: Seat,
) -> Option<Candidate<L::Slot>> {
    let first = |test: &dyn Fn(Change) -> bool| found.clone().find(|c| test(c.change));
    first(&|c| {
        matches!(
            c,
            Change::AsCounters { .. }
                | Change::AsCountersOnThis { .. }
                | Change::RemoveCounters { .. }
        )
    })
    .or_else(|| first(&|c| c == Change::DestroyInstead))
    .or_else(|| first(&|c| shield_follows::gives_another(c, affected)))
    .or_else(|| first(&|c| matches!(c, Change::Half { .. }) && p.amount.to_u64() == 1))
    .or_else(|| first(&|c| matches!(c, Change::Less(n) if p.amount.to_u64() <= n.into())))
}

/// The effect of `found` that has the permanent shuffled into a library
/// ([`Change::PreventForShuffle`]) or gives it to an opponent ([`Change::PreventForControl`]), where
/// it does so whichever applies first, because each of the others leaves some of the damage. None
/// where the permanent would be moved both ways.
pub(super) fn moves_in_any_order<S: Copy>(
    found: &(impl Iterator<Item = Candidate<S>> + Clone),
) -> Option<Candidate<S>> {
    // Those that leave damage that can't be prevented as it is, or only change how much there is.
    let leaves_some = |change| {
        matches!(
            change,
            Change::PreventForShuffle { .. }
                | Change::PreventForControl { .. }
                | Change::ShieldCounter { prevents: false }
                | Change::PreventForCounters {
                    prevents: false,
                    ..
                }
                | Change::PreventForCounter {
                    prevents: false,
                    ..
                }
                | Change::PreventForRemoval {
                    prevents: false,
                    ..
                }
                | Change::PreventForMill {
                    prevents: false,
                    ..
                }
                | Change::PreventForDraw { prevents: false }
                | Change::Multiply(_)
                | Change::MultiplyNext(_)
                | Change::Plus(_)
                | Change::AtLeast(_)
                | Change::AtMost(_)
                | Change::Exactly(1..)
        )
    };
    let shuffles = |c: &Candidate<S>| matches!(c.change, Change::PreventForShuffle { .. });
    let gives = |c: &Candidate<S>| matches!(c.change, Change::PreventForControl { .. });
    let moves = match (found.clone().find(shuffles), found.clone().find(gives)) {
        (Some(_), Some(_)) => None,
        (to_library, to_opponent) => to_library.or(to_opponent),
    };
    moves.filter(|_| found.clone().all(|c| leaves_some(c.change)))
}
