//! Neighbouring values of a part of players' libraries, and of what a loyalty cost removed.

use vellum_card::{Condition, Objects, Players};

use super::super::{Neighbours, leak};
use super::{amounts_matching, recipients_matching};

/// Neighbours of [`Objects::LibraryTop`], [`Objects::LibraryBottom`] and
/// [`Objects::AllButLibraryBottom`]: of other players' libraries, or of another number of cards; and of
/// [`Objects::TopOfYourGraveyard`].
/// None of any other objects.
pub(super) fn part_of_library(
    which: Objects,
    valid: &dyn Fn(Objects) -> bool,
) -> Neighbours<Objects> {
    match which {
        Objects::LibraryTop {
            players: who,
            count,
        }
        | Objects::LibraryBottom {
            players: who,
            count,
        } => {
            let make: fn(&'static Players, &'static vellum_card::Amount) -> Objects =
                if matches!(which, Objects::LibraryTop { .. }) {
                    |players, count| Objects::LibraryTop { players, count }
                } else {
                    |players, count| Objects::LibraryBottom { players, count }
                };
            let mut out: Neighbours<Objects> =
                recipients_matching(*who, &|p| valid(make(leak(p), count)))
                    .into_iter()
                    .map(|(name, p)| (name, make(leak(p), count)))
                    .collect();
            out.extend(
                amounts_matching(*count, &|c| valid(make(who, leak(c))))
                    .into_iter()
                    .map(|(name, count)| (name, make(who, leak(count)))),
            );
            out
        }
        // One card more or fewer, of the graveyard as it is read.
        Objects::TopOfYourGraveyard(count) => crate::costs::unsigned(count)
            .map(|count| (count.to_string(), Objects::TopOfYourGraveyard(count)))
            .filter(|&(_, objects)| valid(objects))
            .collect(),
        Objects::AllButLibraryBottom { players, count } => all_but(players, count, valid),
        // The other end of the pile, and other players' piles.
        Objects::GraveyardBottom(players) => {
            let top = Objects::GraveyardTop {
                players,
                filter: vellum_card::Filter::Any,
            };
            graveyard_end(players, &Objects::GraveyardBottom, top, valid)
        }
        Objects::GraveyardTop { players, filter } => {
            let top = |players| Objects::GraveyardTop { players, filter };
            graveyard_end(players, &top, Objects::GraveyardBottom(players), valid)
        }
        _ => Vec::new(),
    }
}

/// `other`, the other end of the graveyard, and the same end of other players' graveyards.
fn graveyard_end(
    players: &'static Players,
    make: &dyn Fn(&'static Players) -> Objects,
    other: Objects,
    valid: &dyn Fn(Objects) -> bool,
) -> Neighbours<Objects> {
    let mut out: Neighbours<Objects> = recipients_matching(*players, &|p| valid(make(leak(p))))
        .into_iter()
        .map(|(name, p)| (name, make(leak(p))))
        .collect();
    if valid(other) {
        out.push(("the other end of the graveyard".to_owned(), other));
    }
    out
}

/// [`Objects::AllButLibraryBottom`] of other players' libraries, or that leaves one card more or
/// fewer.
fn all_but(
    players: &'static Players,
    count: u8,
    valid: &dyn Fn(Objects) -> bool,
) -> Neighbours<Objects> {
    let all_but = |players, count| Objects::AllButLibraryBottom { players, count };
    let mut out: Neighbours<Objects> =
        recipients_matching(*players, &|p| valid(all_but(leak(p), count)))
            .into_iter()
            .map(|(name, p)| (name, all_but(leak(p), count)))
            .collect();
    let counts = [count.checked_sub(1), count.checked_add(1)];
    out.extend(
        (counts.into_iter().flatten())
            .map(|n| (format!("all but the bottom {n}"), all_but(players, n)))
            .filter(|&(_, changed)| valid(changed)),
    );
    out
}

/// The neighbours of [`Condition::RemovedLoyaltyAtLeast`]: one counter more or fewer.
pub(super) fn removed_loyalty(
    count: u8,
    valid: &dyn Fn(Condition) -> bool,
) -> Neighbours<Condition> {
    ([count.checked_sub(1), count.checked_add(1)]
        .into_iter()
        .flatten())
    .map(|n| (n, Condition::RemovedLoyaltyAtLeast(n)))
    .filter(|&(_, changed)| valid(changed))
    .map(|(n, changed)| (format!("at least {n} loyalty counters removed"), changed))
    .collect()
}
