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
    let found = u64::from(players.count()) + super::on_stack::count_abilities(s, abilities);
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
    // Of the source's own stack, "another" names all but one.
    let tokens = match source.filter(|_| spec.other) {
        Some(source) => s.each_other_token(objects, source.slot),
        None => s.each_token(objects),
    };
    tokens.at_least(need, |slot| {
        spec.filter.matches_wide(s, t, slot, you, &words, x)
    })
}
