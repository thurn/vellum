//! The new targets a spell or ability may be given in place of one it has: a copy's, as it is
//! made, and an entry's on the stack, as an effect changes them. Also the candidates of
//! "[spell or ability] with a single target".
//!
//! Implements: CR 115.9a

use crate::bitboard::Bitboard;
use crate::card::{TargetSpec, Words};
use crate::layout::{Layout, Queue as _};
use crate::state::{StackEntry, State, TargetPlace};
use crate::table::GameTable;

use super::{Itself, TargetSet, candidates_through};
use crate::casting::steps::target_spec;

/// The new targets `entry` may have in place of its target at `place`, for the spec `spec`
/// that target was chosen for, where `itself` says what `entry` is: a copy of a spell made
/// before it is on the stack ([`Itself::copy`]), or an entry on the stack whose targets an
/// effect changes ([`Itself::changing`]).
///
/// A copy's controller chooses among them as the copy is made (see [CR 707.10c]): "If the
/// player chooses to change some or all of the targets, the new targets must be legal. Once
/// the player has decided what the copy's targets will be, the copy is put onto the stack
/// with those targets." The candidates of that target's spec now, less the targets `entry`
/// has for the same spec: the same target can't be chosen twice for one instance of the word
/// "target" (see [CR 115.3]). Targets at places below `decided` have had their choice; those
/// above it are still to be changed, which matters to a spec that restricts its targets by one
/// another ([`super::restricted::narrow`]). The target at `place` itself is among them only if it is still
/// legal; the caller offers to keep it, or takes it out. An entry on the stack reads its
/// candidates through its own source and wording, as it chose them. Specs linked by "another
/// target" keep their targets different ([`super::distinct::fixed`]).
///
/// [CR 707.10c]: https://yawgatog.com/resources/magic-rules/#R70710c
/// [CR 115.3]: https://yawgatog.com/resources/magic-rules/#R1153
pub(crate) fn new_targets<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    entry: &StackEntry<L>,
    spec: &TargetSpec,
    place: TargetPlace,
    itself: Itself<L>,
    decided: usize,
) -> TargetSet<L> {
    let fixed = super::distinct::fixed(s, t, entry, place, usize::MAX);
    candidates_with_fixed(s, t, entry, spec, (place, decided), itself, fixed)
}

/// The candidates after choices in `fixed` have been reserved for other targets.
fn candidates_with_fixed<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    entry: &StackEntry<L>,
    spec: &TargetSpec,
    (place, decided): (TargetPlace, usize),
    itself: Itself<L>,
    fixed: TargetSet<L>,
) -> TargetSet<L> {
    let spec_ix = entry.targets.as_slice()[place.index()].spec();
    let (source, words) = match itself.changing {
        Some(_) => (entry.source(), s.entry_words(entry)),
        // See CR 707.10b: "A copy of an ability has the same source as the original ability."
        None if entry.spell().is_none() => (entry.source(), s.entry_words(entry)),
        // A spell copy has no source, and its words are the original's as printed.
        None => (None, Words::NONE),
    };
    let mut set = candidates_through(
        s,
        t,
        spec,
        entry.controller(),
        itself,
        vellum_kernel::UnsignedNumber::to_u64(entry.x),
        source,
        words,
    );
    if let Some(own) = itself.changing.filter(|&own| own < 64) {
        set.abilities &= !(1 << own);
    }
    set = set.minus(fixed);
    if super::together::compared(spec) {
        super::together::change(s, t, entry, spec, (place, decided), &mut set);
    }
    if let Some(quality) = spec.different {
        super::different::narrow(s, t, entry, spec_ix, Some(place), quality, &mut set);
    }
    if super::restricted::restricts(spec) {
        super::restricted::narrow(
            s,
            t,
            entry,
            spec,
            spec_ix,
            Some(place),
            decided,
            1,
            &mut set,
        );
    }
    // "Of an opponent's choice they control": a new target is one that same opponent controls.
    if spec.chosen_by_opponent == Some(vellum_card::OpponentsChoice::TheyControl)
        && let Some(of) = entry.targets.as_slice()[place.index()].chosen_for()
    {
        set.objects = set.objects.filter(|slot| s.controller(slot) == of);
    }
    if !set.players.is_empty() {
        super::restricted::narrow_owner(s, t, entry, spec_ix, &mut set);
    }
    if !set.objects.is_empty() || !set.players.is_empty() {
        let candidates = |later: &TargetSpec| {
            candidates_through(
                s,
                t,
                later,
                entry.controller(),
                itself,
                vellum_kernel::UnsignedNumber::to_u64(entry.x),
                source,
                words,
            )
        };
        super::restricted::narrow_host(s, t, entry, spec_ix, place, decided, candidates, &mut set);
    }
    set
}

/// The legal targets other than its own that the target at `at` of the entry at `place` on
/// the stack may be changed to, as an effect changes it (see CR 115.7a): "each target can be
/// changed only to another legal target." None where the target's spec is unknown.
pub(crate) fn changed_targets<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    place: usize,
    at: TargetPlace,
    decided: usize,
) -> Option<TargetSet<L>> {
    let mut set = selectable_targets(s, t, place, at, decided)?;
    set.remove(s.stack()[place].targets.as_slice()[at.index()]);
    Some(set)
}

/// [`changed_targets`] with the target's own, where that is still legal: what it may be
/// reselected among (see CR 115.7).
pub(crate) fn selectable_targets<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    place: usize,
    at: TargetPlace,
    decided: usize,
) -> Option<TargetSet<L>> {
    let entry = &s.stack()[place];
    let target = entry.targets.as_slice()[at.index()];
    let spec = target_spec(s, t, entry, target.spec())?;
    Some(new_targets(
        s,
        t,
        entry,
        spec,
        at,
        Itself::changing(entry, place),
        decided,
    ))
}

/// The replacements for the target at `at`, and whether it can be kept, as an effect chooses
/// new targets for the entry that was `original` before the first of them changed. Only earlier choices bind distinctness (see [CR 115.7e]): "only the final set of
/// targets is evaluated to determine whether the change is legal." The caller checks that each
/// option leaves a way to finish the remaining choices.
///
/// [CR 115.7e]: https://yawgatog.com/resources/magic-rules/#R1157e
pub(crate) fn choose_new_at<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    place: usize,
    at: TargetPlace,
    original: &StackEntry<L>,
) -> (TargetSet<L>, bool) {
    let entry = &s.stack()[place];
    let target = entry.targets.as_slice()[at.index()];
    let fixed = super::distinct::fixed(s, t, entry, at, at.index());
    let can_keep = !fixed.contains(target);
    let Some(spec) = target_spec(s, t, entry, target.spec()) else {
        return (TargetSet::empty(), can_keep);
    };
    let mut set = candidates_with_fixed(
        s,
        t,
        entry,
        spec,
        (at, at.index()),
        Itself::changing(entry, place),
        fixed,
    );
    set.remove(target);
    let keep = can_keep
        && (set.is_empty() || super::restricted::may_keep(s, t, entry, original, spec, at));
    (set, keep)
}

/// Whether `spells` and `abilities` (a bit for each place on the stack) name something and each is a
/// spell or ability on the stack with exactly one target, as "if it has a single target" asks ([`vellum_card::Condition::HasSingleTarget`]). What was chosen
/// is counted, as [`with_its_targets`] counts it (see [CR 115.9a]): "not the number of its
/// targets that are currently legal."
///
/// [CR 115.9a]: https://yawgatog.com/resources/magic-rules/#R1159a
#[cold]
#[inline(never)]
pub(crate) fn have_a_single_target<L: Layout>(
    s: &State<L>,
    spells: Bitboard<L::Slot>,
    abilities: u64,
) -> bool {
    let single = |place: usize| (s.stack().get(place)).is_some_and(|e| e.targets.len() == 1);
    (!spells.is_empty() || abilities != 0)
        && spells.all(|slot| s.spell_stack_position(slot).is_some_and(single))
        && (0..64).all(|place| abilities & (1 << place) == 0 || single(place))
}

/// The members of `set` that a spec "with a single target" or "with one or more targets" may choose ([CR 115.9a]): "An
/// object that looks for a "[spell or ability] with [a number of] targets" checks the number
/// of times any object or player was chosen as the target of that spell or ability when it
/// was put on the stack, not the number of its targets that are currently legal. If the same
/// object or player became a target more than once, each of those instances is counted
/// separately." Each chosen target is one entry of a stack entry's targets, so a spell or
/// ability with exactly one entry passes, or with any entry where one or more are asked for. A permanent in `set` passes as it is.
///
/// [CR 115.9a]: https://yawgatog.com/resources/magic-rules/#R1159a
#[cold]
#[inline(never)]
pub(super) fn with_its_targets<L: Layout>(
    s: &State<L>,
    spec: &TargetSpec,
    mut set: TargetSet<L>,
) -> TargetSet<L> {
    for (place, entry) in s.stack().iter().enumerate() {
        let chosen = entry.targets.len();
        if chosen == 1 || (chosen > 1 && !spec.single_target) {
            continue;
        }
        if let Some(spell) = entry.spell() {
            set.objects.remove(spell.slot);
        } else if place < 64 {
            set.abilities &= !(1 << place);
        }
    }
    set
}
