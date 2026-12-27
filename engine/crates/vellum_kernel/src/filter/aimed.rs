//! What an ability on the stack targets, asked of the ability as of a spell
//! ([`Filter::Targets`]): "target spell or ability that targets a permanent you control".
//!
//! Implements: none. The parent module reads the targets (see CR 115.9b).

use vellum_card::{Objects, Recipients, Words, Zone};

use super::Filter;
use super::combined::targets_match;
use crate::ids::Seat;
use crate::layout::{Layout, Queue as _};
use crate::stack::{AbilityTarget, StackEntry, Target};
use crate::state::State;
use crate::table::GameTable;

/// Whether the ability `entry` targets what `filter` asks, read for `you` with the filter's source
/// as `x` ([`super::source_as_x`]). Each part of `filter` that asks anything else describes only a
/// spell, and an ability passes it: "target activated ability, triggered ability, or legendary
/// spell".
#[cold]
#[inline(never)]
pub fn ability_targets<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    entry: &StackEntry<L>,
    filter: &Filter,
    you: Seat,
    words: &Words,
    x: u32,
) -> bool {
    verdict(filter, &|what, only| {
        targets_match(s, t, entry.targets.as_slice(), what, only, you, words, x)
    }) != Some(false)
}

/// What `filter` says of an ability, where `targets` answers each [`Filter::Targets`] in it. None if
/// it asks only about spells.
fn verdict(filter: &Filter, targets: &dyn Fn(&Recipients, bool) -> bool) -> Option<bool> {
    if let Filter::Targets { what, only } = filter {
        return Some(targets(what, *only));
    }
    if let Filter::Not(inner) = filter {
        return verdict(inner, targets).map(|answer| !answer);
    }
    let (Filter::All(parts) | Filter::AnyOf(parts)) = filter else {
        return None;
    };
    let every = matches!(filter, Filter::All(_));
    let answers = parts.iter().filter_map(|part| verdict(part, targets));
    answers.reduce(|a, b| if every { a && b } else { a || b })
}

/// Whether `target`, an ability on the stack, is one of `objects`: only "a spell or ability that
/// targets [something]" names abilities, a [`Filter::Targets`] over the stack. An ability that has
/// left the stack is none.
#[cold]
#[inline(never)]
pub(super) fn is_named<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    target: Target<L>,
    objects: Option<&Objects>,
    you: Seat,
    words: &Words,
    x: u32,
) -> bool {
    let Some(AbilityTarget::At(place)) = target.as_ability() else {
        return false;
    };
    let Some(Objects::All {
        zone: Zone::Stack,
        filter: filter @ Filter::Targets { .. },
    }) = objects
    else {
        return false;
    };
    (s.stack().get(place)).is_some_and(|entry| ability_targets(s, t, entry, filter, you, words, x))
}
