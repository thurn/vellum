//! "Isn't the target of an ability from another creature named [name]"
//! ([`Filter::TargetedByAbilityOf`]): the abilities on the stack that target an object, asked
//! about their sources.
//!
//! Implements: none. Reads the stack for the parent module (see CR 115.1, CR 608.2h).

use vellum_card::{Filter, Objects, Words};

use super::{Evaluate, object_as_x};
use crate::ids::Seat;
use crate::layout::{Layout, Queue as _};
use crate::state::{ObjectRef, State};
use crate::table::GameTable;

/// Whether an ability on the stack targets the object in `slot` and has a source that `source`
/// accepts. `x` is the source of the filter itself as [`super::object_as_x`] writes it, which
/// "another" in `source` leaves out, so an ability never counts against its own source.
#[cold]
#[inline(never)]
#[allow(clippy::too_many_arguments)]
pub(super) fn targeted_by_ability<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    source: &Filter,
    you: Seat,
    words: &Words,
    x: u32,
) -> bool {
    let object = s.object_ref(slot);
    s.stack().iter().any(|entry| {
        (entry.targets.as_slice().iter()).any(|target| target.as_object() == Some(object))
            && (entry.source()).is_some_and(|of| accepts(s, t, of, source, you, words, x))
    })
}

/// Whether `filter` accepts `of`, the source of an ability, by its characteristics now, or for a
/// source that has left, as it last existed (see [CR 608.2h]). The card table refuses any part
/// that this can't read of a source that has left.
///
/// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
fn accepts<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    of: ObjectRef<L>,
    filter: &Filter,
    you: Seat,
    words: &Words,
    x: u32,
) -> bool {
    let each = |part: &Filter| accepts(s, t, of, part, you, words, x);
    if let Filter::All(parts) = filter {
        return parts.iter().all(each);
    }
    if let Filter::AnyOf(parts) = filter {
        return parts.iter().any(each);
    }
    // "Another": not the object whose ability is choosing. One that left its zone and came back
    // is a new object (see CR 400.7), so it is another one.
    if let Filter::Not(Filter::OneOf(Objects::This)) = filter {
        return object_as_x(of) != x;
    }
    if let Filter::Not(part) = filter {
        return !each(part);
    }
    if s.is_current(of) && !s.object(of.slot).is_phased_out() {
        return filter.matches(s, t, of.slot, you, words);
    }
    let Some(row) = s.last_known(of) else {
        return false;
    };
    if let Filter::Types(types) = *filter {
        row.derived.types.intersects(types)
    } else if let Filter::SubtypeWord(word) = *filter {
        (row.derived.subtypes).contains(t.subtypes(), word.read(words))
    } else if let Filter::Named(name) = *filter {
        row.copiable.names(t).contains(&Some(name))
    } else {
        *filter == Filter::Any
    }
}

/// Whether `filter` asks what abilities target a candidate, itself or through a filter it is made
/// of. A target's reader then passes the ability's source as X, for "another".
pub fn reads_targeting_abilities(filter: &Filter) -> bool {
    if let Filter::Not(part) = filter {
        reads_targeting_abilities(part)
    } else if let Filter::All(parts) | Filter::AnyOf(parts) = filter {
        parts.iter().any(reads_targeting_abilities)
    } else {
        matches!(filter, Filter::TargetedByAbilityOf(_))
    }
}
