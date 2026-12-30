//! The neighbours of what a permanent does with each object it chooses as it enters
//! ([`Rewrite::ForEach`]).

use vellum_card::{CounterKind, EntryAction, Filter, Rewrite};

use super::super::{Neighbours, costs, leak, operands, targets};
/// The neighbours of "you may put N cards your opponents own from exile into their owners'
/// graveyards" as a permanent enters: another number of cards. It reads no filter.
fn processed(n: u8, per: u8, filter: &'static Filter) -> Neighbours<Rewrite> {
    (costs::unsigned(n).filter(|&n| n >= 1))
        .map(|n| {
            let action = EntryAction::Process(n);
            let changed = Rewrite::ForEach {
                action,
                per,
                filter,
            };
            (format!("processes {n}"), changed)
        })
        .collect()
}

/// The neighbours of a list of the kinds of counter that a discard may give: the list without each.
fn without_a_kind(kinds: &'static [CounterKind]) -> Neighbours<&'static [CounterKind]> {
    (kinds.iter())
        .map(|&kind| {
            operands::fixed_counter(kind);
            let rest: Vec<_> = kinds.iter().copied().filter(|&k| k != kind).collect();
            (format!("no {} counter", kind.name()), &*Vec::leak(rest))
        })
        .collect()
}

/// The neighbours of "enters with `per` +1/+1 counters for each [`filter`] sacrificed/revealed"
/// (devour, amplify): another count, and the filter's neighbours.
pub(super) fn for_each_rewrite(
    action: EntryAction,
    per: u8,
    filter: &'static Filter,
) -> Neighbours<Rewrite> {
    let mut out: Neighbours<Rewrite> = costs::unsigned(per)
        .filter(|&n| n >= 1)
        .map(|n| {
            (
                n.to_string(),
                Rewrite::ForEach {
                    action,
                    per: n,
                    filter,
                },
            )
        })
        .collect();
    if let EntryAction::Process(n) = action {
        out.extend(processed(n, per, filter));
        return out;
    }
    if let EntryAction::DiscardForCounters(kinds) = action {
        out.extend(without_a_kind(kinds).into_iter().map(|(name, kinds)| {
            let action = EntryAction::DiscardForCounters(kinds);
            let changed = Rewrite::ForEach {
                action,
                per,
                filter,
            };
            (name, changed)
        }));
    }
    // As many counters for each one as devour gives, or for each one sacrificed.
    if let EntryAction::SacrificeForThatMany = action {
        let action = EntryAction::Sacrifice;
        let changed = Rewrite::ForEach {
            action,
            per,
            filter,
        };
        out.push(("devour 1, not X".to_owned(), changed));
    }
    let scope = match action {
        EntryAction::Sacrifice
        | EntryAction::SacrificeForThatMany
        | EntryAction::SacrificeForSize
        | EntryAction::ReturnToHand
        | EntryAction::RemoveAllCounters
        | EntryAction::RemoveEveryCounter => targets::Scope::Battlefield,
        EntryAction::RevealFromHand
        | EntryAction::ExileFromGraveyard
        | EntryAction::ExileOneFromAnyGraveyard
        | EntryAction::ExileOneFromYourGraveyard
        | EntryAction::ExileAnyFromYourGraveyard
        | EntryAction::DiscardForCounters(_)
        | EntryAction::Process(_) => targets::Scope::Card,
    };
    out.extend(
        targets::filters_in(*filter, scope)
            .into_iter()
            .map(|(name, changed)| {
                (
                    name,
                    Rewrite::ForEach {
                        action,
                        per,
                        filter: leak(changed),
                    },
                )
            }),
    );
    out
}
