//! Neighbours of what an ability targets: the filter of each target, and the "spell that
//! targets" filter ([`Filter::Targets`]), whose "targets" and "targets only" are each other's
//! neighbours, as a card writer could mistake one for the other.
//!
//! A target's filter has narrower neighbours, which make a target a scenario chose illegal:
//! "target artifact" for "target creature", "target creature" for "target permanent", "you
//! control" for "an opponent controls", "black" for "nonblack", and one alternative of "any
//! of" dropped. A wider filter has none: it only gives the player more choices, and a scenario
//! that names its target picks the same one. Only the number of candidates a decision offers
//! tells it apart, and the oracles do not compare that (`Decision`, which both skip).

use std::cell::Cell;

use vellum_card::trigger::Subject;
use vellum_card::{Filter, Players, TargetKind, TargetSpec, Trigger, Types};

use super::{Neighbours, at, leak, leak_slice, operands, record, what};

thread_local! {
    /// The targets of the ability whose neighbours are being made, for a helper such as
    /// `operands::objects` that is given "target 0" but not what the ability targets.
    static TARGETS: Cell<&'static [TargetSpec]> = const { Cell::new(&[]) };
}

/// Runs `f` with `targets` as the targets of the ability whose neighbours it makes.
pub(super) fn targeting<R>(targets: &'static [TargetSpec], f: impl FnOnce() -> R) -> R {
    let outer = TARGETS.replace(targets);
    let out = f();
    TARGETS.set(outer);
    out
}

/// The targets of the ability whose neighbours are being made ([`targeting`]).
pub(super) fn targets() -> &'static [TargetSpec] {
    TARGETS.get()
}

/// The narrower filters of the target `spec`, at `node`, with a site recorded for each part of
/// its filter. The site of the filter itself is the caller's, which adds its other neighbours
/// to these.
pub(super) fn filters(spec: &TargetSpec, node: &str) -> Neighbours<Filter> {
    at(node, || match spec.kind {
        // "Target opponent" for "target player". "Target player" for "target opponent" is
        // wider, and "you" is no target a card names, so the player inside "opponent" has no
        // neighbour.
        TargetKind::Player => match spec.filter {
            Filter::Any => vec![(
                "target opponent".to_owned(),
                Filter::Whose(&Players::EachOpponent),
            )],
            _ => Vec::new(),
        },
        // An ability on the stack has no characteristics the filter of a card could name.
        kind if kind.abilities().is_some() => Vec::new(),
        _ if spec.filter == Filter::Any => vec![(
            "filter creatures".to_owned(),
            Filter::Types(Types::CREATURE),
        )],
        _ => parts(spec.filter, node),
    })
}

/// The narrower neighbours of `filter`, at `node`, with a site recorded for each of its parts:
/// another card type, an alternative of "any of" dropped, "creature" for "noncreature", and
/// "you" and "an opponent" for each other as the controller.
fn parts(filter: Filter, node: &str) -> Neighbours<Filter> {
    match filter {
        // "Artifact" for a type set that holds "creature", and "creature" for one that does
        // not, so that a target of the card's type is no target of its neighbour's.
        Filter::Types(types) => {
            let other = if types.contains(Types::CREATURE) {
                Types::ARTIFACT
            } else {
                Types::CREATURE
            };
            vec![(format!("filter types {other:?}"), Filter::Types(other))]
        }
        Filter::All(parts) | Filter::AnyOf(parts) => {
            let any_of = matches!(filter, Filter::AnyOf(_));
            let rebuild = |parts: Vec<Filter>| match parts.as_slice() {
                [one] => *one,
                _ if any_of => Filter::AnyOf(leak_slice(parts)),
                _ => Filter::All(leak_slice(parts)),
            };
            let mut out = Vec::new();
            for (i, &part) in parts.iter().enumerate() {
                let inner = parts_recorded(part, node, usize::from(any_of));
                if any_of {
                    let mut rest = parts.to_vec();
                    rest.remove(i);
                    out.push((format!("drop filter part {i}"), rebuild(rest)));
                }
                for (name, changed) in inner {
                    let mut changed_parts = parts.to_vec();
                    changed_parts[i] = changed;
                    out.push((format!("filter part {i} {name}"), rebuild(changed_parts)));
                }
            }
            out
        }
        // A neighbour of a part inside "non-" is wider wherever the neighbour of the part
        // is narrower, so each node inside it has one neighbour: "non-" dropped.
        Filter::Not(inner) => {
            inner.walk(&mut |part| record(node, || super::node_what(part), 1));
            vec![("drop not".to_owned(), *inner)]
        }
        Filter::Whose(who) => operands::chooser(*who)
            .into_iter()
            .map(|(name, who)| (name, Filter::Whose(leak(who))))
            .collect(),
        Filter::Owned(who) => operands::chooser(*who)
            .into_iter()
            .map(|(name, who)| (name, Filter::Owned(leak(who))))
            .collect(),
        _ => Vec::new(),
    }
}

/// [`parts`] of `part`, a part of a larger filter, recording a site for `part` itself with its
/// own neighbours and the `more` its whole gives it, such as its being dropped.
fn parts_recorded(part: Filter, node: &str, more: usize) -> Neighbours<Filter> {
    let found = parts(part, node);
    record(node, || what("Filter", &part), found.len() + more);
    found
}

/// `filter` with the `only` of one "spell that targets" in it flipped, for each it holds.
pub(super) fn only_flips(filter: Filter) -> Neighbours<Filter> {
    match filter {
        Filter::Targets { what, only } => vec![(
            format!("targets only {}", !only),
            Filter::Targets { what, only: !only },
        )],
        Filter::Not(inner) => only_flips(*inner)
            .into_iter()
            .map(|(name, inner)| (name, Filter::Not(leak(inner))))
            .collect(),
        Filter::All(parts) | Filter::AnyOf(parts) => {
            let mut out = Vec::new();
            for (i, &part) in parts.iter().enumerate() {
                for (name, changed) in only_flips(part) {
                    let mut parts = parts.to_vec();
                    parts[i] = changed;
                    let parts = leak_slice(parts);
                    out.push((
                        name,
                        if matches!(filter, Filter::All(_)) {
                            Filter::All(parts)
                        } else {
                            Filter::AnyOf(parts)
                        },
                    ));
                }
            }
            out
        }
        _ => Vec::new(),
    }
}

/// `trigger` with the `only` of a "spell that targets" in its subject's filter flipped.
pub(super) fn subject_only_flips(trigger: &Trigger) -> Neighbours<Trigger> {
    let (filter, wrap): (Filter, fn(Filter) -> Subject) = match trigger.subject {
        Subject::A(filter) => (filter, Subject::A),
        Subject::Another(filter) => (filter, Subject::Another),
        Subject::ThisOr(filter) => (filter, Subject::ThisOr),
        _ => return Vec::new(),
    };
    only_flips(filter)
        .into_iter()
        .map(|(name, filter)| {
            (
                name,
                Trigger {
                    subject: wrap(filter),
                    ..*trigger
                },
            )
        })
        .collect()
}
