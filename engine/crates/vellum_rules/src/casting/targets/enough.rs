//! Whether a spec has enough candidates for its spell or ability to be cast or activated.
//!
//! Implements: none. Applies the parent module's rules on choosing targets.

use super::{
    GameTable, Itself, Layout, ObjectRef, Seat, State, TargetSet, TargetSpec, Words,
    candidates_through, compared_with, different, domain, restricted, says_other, together,
    unshared,
};
use crate::filter::Evaluate as _;

/// Whether [`candidates_through`] holds at least `spec.count` targets, found without testing the
/// filter on more objects than that takes.
#[allow(clippy::too_many_arguments)]
pub(in crate::casting) fn enough_candidates<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    spec: &TargetSpec,
    you: Seat,
    itself: Itself<L>,
    x: u64,
    source: Option<ObjectRef<L>>,
    words: &dyn Fn() -> Words,
) -> bool {
    if let Some(quality) = spec.sharing {
        let set = candidates_through(s, t, spec, you, itself, x, source, words());
        return together::enough_share(s, t, quality, set.objects, spec.required().into());
    }
    if spec.no_shared_type {
        let set = candidates_through(s, t, spec, you, itself, x, source, words());
        return unshared::any_pair(s, t, set.objects);
    }
    if let Some(stat) = spec.same_value {
        let set = candidates_through(s, t, spec, you, itself, x, source, words());
        return together::most_equal(s, t, stat, set.objects) >= spec.required_at(x);
    }
    if let Some(quality) = spec.different {
        let set = candidates_through(s, t, spec, you, itself, x, source, words());
        return different::most(s, t, set, quality) >= spec.required_at(x);
    }
    // "Four target cards from a single graveyard": one graveyard must hold them all.
    if spec.same_owner {
        let set = candidates_through(s, t, spec, you, itself, x, source, words());
        return restricted::most(s, spec, set) >= spec.required_at(x);
    }
    // "For each player, choose target permanent that player controls": each must control one.
    // "For each opponent" and "for each graveyard" pass over one that has nothing to target.
    if spec.one_each_that_has() {
        return true;
    }
    if spec.one_each() {
        let set = candidates_through(s, t, spec, you, itself, x, source, words());
        return restricted::most(s, spec, set) >= u64::from(restricted::fixed(s, spec, you, 0));
    }
    let TargetSet {
        objects,
        players,
        abilities,
    } = domain(s, t, spec, you, itself, source);
    if says_other(s, spec, objects, source).is_some() {
        let set = candidates_through(s, t, spec, you, itself, x, source, words());
        return set.count(s) >= spec.required_at(x);
    }
    let found = players.count() + abilities.count_ones();
    let Some(need) = usize::try_from(spec.required_at(x))
        .unwrap_or(usize::MAX)
        .checked_sub(usize::try_from(found).expect("at most the players and stack abilities"))
    else {
        return true;
    };
    if need == 0 {
        return true;
    }
    let words = words();
    let Some(x) = compared_with(s, t, spec, you, x, source, &itself) else {
        return false;
    };
    if !s.has_stacks() {
        return objects.at_least(need, |slot| {
            spec.filter.matches_wide(s, t, slot, you, &words, x)
        });
    }
    let mut total = 0u64;
    let mut rest = objects;
    while let Some(slot) = rest.min(|slot| slot) {
        rest.remove(slot);
        if spec.filter.matches_wide(s, t, slot, you, &words, x) {
            total = total.saturating_add(s.multiplicity(slot));
            if total >= u64::try_from(need).unwrap_or(u64::MAX) {
                return true;
            }
        }
    }
    false
}
