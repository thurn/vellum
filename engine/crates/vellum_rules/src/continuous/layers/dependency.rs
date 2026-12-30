//! The order of the effects of one layer when one depends on another ([CR 613.8]):
//! "Within a layer or sublayer, determining which order effects are applied in is sometimes
//! done using a dependency system. If a dependency exists, it will override the timestamp
//! system."
//!
//! Whether one effect depends on another is found by trying it, never from a list of cards
//! or kinds: the other is applied to the layer results, the first's existence, set and change
//! are compared before and after, and the results are put back. Each effect declares what it
//! reads and what it writes among the characteristics, and a pair whose sets do not meet is
//! never tried, so a layer whose effects read nothing the others write applies in timestamp
//! order with no trial.
//!
//! The effects of characteristic-defining abilities are compared only with each other
//! ([CR 613.8a], (c)): the cards' only ones define power and toughness, in layer 7a, where
//! no other effect applies.
//!
//! Implements: CR 613.8
//!
//! [CR 613.8]: https://yawgatog.com/resources/magic-rules/#R6138
//! [CR 613.8a]: https://yawgatog.com/resources/magic-rules/#R6138a

use vellum_card::MODIFY_PARTS;
use vellum_kernel::derive::Rederive;

use super::{Apply, Begun, apply, apply_one, members};
use crate::bitboard::Bitboard;
use crate::fixed::Full;
use crate::layout::{Layout, Queue, Table};
use crate::state::{BATTLEFIELD, Characteristics, Derived, LayerChange};
use crate::table::{Capability, GameTable};

/// The static abilities that began in an earlier layer, with the sets they began on
/// ([`Begun`]).
type Carried<L> = Option<<L as Layout>::Queue<Begun<L>, 32>>;

/// [`Carried`], lent to read.
type Read<'b, L> = Option<&'b <L as Layout>::Queue<Begun<L>, 32>>;

/// Whether some effect of `segment`, the effects of one layer in timestamp order, reads what
/// another writes, so that it may depend on it: the test that keeps every other layer free
/// of trials. A layer whose effects write nothing any effect reads, as the layers of power
/// and toughness, is answered with no look at a card; any other with a few ANDs for each
/// pair.
pub(super) fn may_depend<L: Layout>(
    s: &Rederive<'_, L>,
    t: &GameTable,
    segment: &[Apply<L>],
) -> bool {
    let written = (segment.iter()).fold(Characteristics::NONE, |w, a| w.union(a.change.writes()));
    // A keyword given or taken changes what another effect applies to only if that one asks for
    // a keyword or toxic.
    if !(written.intersects(Characteristics::READABLE)
        || written.intersects(Characteristics::ADDS_ABILITIES)
            && t.can(Capability::ReadsKeywordsInLayer6))
    {
        return false;
    }
    segment.iter().enumerate().any(|(i, a)| {
        let reads = reads(s, t, a);
        reads != Characteristics::NONE
            && segment
                .iter()
                .enumerate()
                .any(|(j, b)| i != j && !same_effect(a, b) && reads.intersects(b.change.writes()))
    })
}

/// Applies `segment`, the effects of one layer, each after those it depends on
/// ([CR 613.8b]): "An effect dependent on one or more other effects waits to apply until
/// just after all of those effects have been applied. If multiple dependent effects would
/// apply simultaneously in this way, they're applied in timestamp order relative to each
/// other. If several dependent effects form a dependency loop, then this rule is ignored and
/// the effects in the dependency loop are applied in timestamp order." After each, the
/// dependencies of those left are found again ([CR 613.8c]): "After each effect is applied,
/// the order of remaining effects is reevaluated".
///
/// `trials` counts the trials of one effect against another ([`depends`]). Nothing here
/// allocates in a fixed layout: the engine's loop never does.
///
/// Out of line: only a layer with effects that may depend on each other comes here.
///
/// [CR 613.8b]: https://yawgatog.com/resources/magic-rules/#R6138b
/// [CR 613.8c]: https://yawgatog.com/resources/magic-rules/#R6138c
#[inline(never)]
pub(super) fn apply_ordered<L: Layout>(
    s: &mut Rederive<'_, L>,
    t: &GameTable,
    segment: &[Apply<L>],
    begun: &mut Carried<L>,
    trials: &mut u64,
    trace: &mut impl super::Trace<L>,
) -> Result<(), Full> {
    let mut applied = Ok(());
    // One representative index in `segment` per continuous effect, in timestamp order. All
    // parts of one static ability in this layer share the representative of their earliest
    // part, so dependency ordering treats the static ability as one effect (CR 613.8a) and
    // never interleaves another effect between its parts.
    let mut pending: L::Queue<usize, 192> = Default::default();
    for i in 0..segment.len() {
        if in_parts(&segment[i])
            && segment[..i]
                .iter()
                .any(|prev| same_effect(prev, &segment[i]))
        {
            continue;
        }
        pending.push_bounded(i);
    }
    while !pending.is_empty() {
        // The earliest that depends on none left, or, with every one waiting, the earliest
        // in a loop of dependencies.
        let read = begun.as_ref();
        let waits = |s: &mut Rederive<'_, L>, k: usize, trials: &mut u64| {
            pending
                .iter()
                .any(|&p| depends(s, t, segment, k, p, read, trials))
        };
        let mut next = None;
        for (i, &k) in pending.iter().enumerate() {
            if !waits(s, k, trials) {
                next = Some(i);
                break;
            }
        }
        let next = next
            .or_else(|| {
                (0..pending.len())
                    .find(|&i| in_loop(s, t, segment, pending.as_slice(), i, read, trials))
            })
            .unwrap_or(0);
        let rep = pending.remove(next);
        for a in parts_of(segment, rep) {
            applied = applied.and(apply_one(s, t, a, begun, trace));
        }
    }
    applied
}

/// Whether the effect at `k` of `pending` (places in `segment`) reaches itself through what
/// each effect left depends on: a search over the effects, each visited once.
fn in_loop<L: Layout>(
    s: &mut Rederive<'_, L>,
    t: &GameTable,
    segment: &[Apply<L>],
    pending: &[usize],
    k: usize,
    begun: Read<'_, L>,
    trials: &mut u64,
) -> bool {
    let start = pending[k];
    // A bit for each place of `segment` already met.
    let mut seen: L::Queue<u64, 3> = Default::default();
    for _ in 0..segment.len().div_ceil(64) {
        // A Small segment has at most 192 effects. A Large queue can grow.
        seen.push_bounded(0);
    }
    let mut stack: L::Queue<usize, 192> = Default::default();
    stack.push_bounded(start);
    while let Some(j) = stack.pop() {
        for &p in pending {
            if !depends(s, t, segment, j, p, begun, trials) {
                continue;
            }
            if p == start {
                return true;
            }
            let (word, bit) = (p / 64, 1u64 << (p % 64));
            let seen = &mut seen.as_mut_slice()[word];
            if *seen & bit == 0 {
                *seen |= bit;
                // Each place is pushed once, and there are no more than the stack holds.
                stack.push_bounded(p);
            }
        }
    }
    false
}

/// Whether the effect at `a` depends on the effect at `b` ([CR 613.8a]): "applying the other
/// would change the text or the existence of the first effect, what it applies to, or what
/// it does to any of the things it applies to". Tried only when some part of `b` writes what
/// some part of `a` reads: all parts of `b` in this layer are applied to the layer results,
/// `a`'s existence, set and settled changes are compared with what they were, and the results
/// are put back. Each trial counts in `trials`.
///
/// [CR 613.8a]: https://yawgatog.com/resources/magic-rules/#R6138a
fn depends<L: Layout>(
    s: &mut Rederive<'_, L>,
    t: &GameTable,
    segment: &[Apply<L>],
    a: usize,
    b: usize,
    begun: Read<'_, L>,
    trials: &mut u64,
) -> bool {
    if a == b || !group_reads(s, t, segment, a).intersects(group_writes(segment, b)) {
        return false;
    }
    *trials += 1;
    let before = what_it_does(s, t, segment, a, begun);
    let saved: L::Table<Derived<L>, BATTLEFIELD> = {
        let rows = s.rows();
        Table::from_fn(|i| rows.get(i).copied().unwrap_or_default())
    };
    let grants = s.grant_rows().len();
    if let Some(members) = members(s, t, &segment[b], begun) {
        for part in parts_of(segment, b) {
            let by = super::reader(s, part);
            let granter = super::granted::granter(s, part);
            // A removal past a mask's width, or a grant past the table's room, changes the trial
            // no more than the game, which stalls once the effect applies for real.
            let _ = apply::apply_to_members(s, t, members, part.source, part.change, by, granter);
        }
    }
    let after = what_it_does(s, t, segment, a, begun);
    let len = s.rows().len();
    s.results().copy_from_slice(&saved.as_slice()[..len]);
    s.truncate_grants(grants);
    before != after
}

/// The permanents an effect applies to and the settled change of each of its parts in this
/// layer (or `Full` on overflow), how many there are, and a hash of the abilities they lend.
type EffectAction<L> = (
    Option<Bitboard<<L as Layout>::Slot>>,
    [Result<LayerChange<L>, crate::fixed::Full>; MODIFY_PARTS],
    usize,
    u64,
);

/// What the effect at `rep` does now: the permanents it applies to, none if it does not
/// exist, the settled change of each of its parts in this layer, and the abilities it lends.
fn what_it_does<L: Layout>(
    s: &mut Rederive<'_, L>,
    t: &GameTable,
    segment: &[Apply<L>],
    rep: usize,
    begun: Read<'_, L>,
) -> EffectAction<L> {
    let members = members(s, t, &segment[rep], begun);
    let mut changes = [Ok(LayerChange::SwitchPt); MODIFY_PARTS];
    let mut count = 0;
    let mut lends = 0u64;
    for a in parts_of(segment, rep) {
        // An effect that applies to nothing settles no amount.
        changes[count] = if members.is_some() {
            apply::settle(s, t, a.source, a.change, super::reader(s, a))
        } else {
            Ok(a.change)
        };
        count += 1;
        lends = lends.rotate_left(1);
        if members.is_some()
            && reads(s, t, a).intersects(Characteristics::LENDS_ABILITIES)
            && let Some(row) = super::granted::lending_row(s, t, a)
        {
            lends ^= s.lending_so_far(t, row);
        }
    }
    (members, changes, count, lends)
}

/// All parts in `segment` of the continuous effect represented by `segment[rep]`, in their
/// order in `segment` (ascending `part` order for a static ability).
fn parts_of<L: Layout>(segment: &[Apply<L>], rep: usize) -> impl Iterator<Item = &Apply<L>> {
    let head = &segment[rep];
    let tail = if in_parts(head) {
        &segment[rep + 1..]
    } else {
        &[]
    };
    core::iter::once(head).chain(tail.iter().filter(move |a| same_effect(head, a)))
}

/// The characteristics read by any part of the effect represented by `segment[rep]`.
fn group_reads<L: Layout>(
    s: &Rederive<'_, L>,
    t: &GameTable,
    segment: &[Apply<L>],
    rep: usize,
) -> Characteristics {
    parts_of(segment, rep).fold(Characteristics::NONE, |r, a| r.union(reads(s, t, a)))
}

/// The characteristics written by any part of the effect represented by `segment[rep]`.
fn group_writes<L: Layout>(segment: &[Apply<L>], rep: usize) -> Characteristics {
    parts_of(segment, rep).fold(Characteristics::NONE, |w, a| w.union(a.change.writes()))
}

/// Whether `a` is a part of a static ability's effect that has several, of a permanent, of an
/// emblem or of a permanent that has left.
fn in_parts<L: Layout>(a: &Apply<L>) -> bool {
    a.parts > 1
        && (a.from.is_some()
            || matches!(
                a.target,
                super::Target::Emblem { .. } | super::Target::Lingering { .. }
            ))
}

/// Whether `a` and `b` are parts of one static ability's effect, which apply in the order
/// the card says them ([CR 613.6]) and never wait for each other.
///
/// "Can't have or gain [keywords]" ([`LayerChange::ForbidKeywords`]) is kept separate because
/// its key places it after every other layer-6 effect ([`super::Apply::key`], see [CR 101.2]).
///
/// [CR 613.6]: https://yawgatog.com/resources/magic-rules/#R6136
/// [CR 101.2]: https://yawgatog.com/resources/magic-rules/#R1012
fn same_effect<L: Layout>(a: &Apply<L>, b: &Apply<L>) -> bool {
    match (a.from, b.from) {
        (Some((x, _)), Some((y, _))) => {
            x == y
                && (a.order, a.grant_source) == (b.order, b.grant_source)
                && matches!(a.change, LayerChange::ForbidKeywords(_))
                    == matches!(b.change, LayerChange::ForbidKeywords(_))
        }
        (None, None) => match (a.target, b.target) {
            (super::Target::Emblem { .. }, _) => (a.target, a.order) == (b.target, b.order),
            (super::Target::Lingering { at, .. }, super::Target::Lingering { at: other, .. }) => {
                at == other
            }
            _ => false,
        },
        _ => false,
    }
}

/// The characteristics finding `a`'s existence, set and change reads of the layer results.
/// A static ability exists while its permanent has not lost it, which only a removal
/// changes; one that finds its set as it applies reads what its filter and "as long as"
/// read; one whose amount the layers read reads what the amount counts.
fn reads<L: Layout>(s: &Rederive<'_, L>, t: &GameTable, a: &Apply<L>) -> Characteristics {
    // The effect of a permanent that has left exists always, and its later parts apply to the set
    // that its first found.
    if let super::Target::Lingering { at, begins, .. } = a.target {
        let Some(spec) = super::lingering::ability_of(s, t, at).layer() else {
            unreachable!("only a static ability with a continuous effect goes on");
        };
        let reads = apply::amount_reads(spec, a.change);
        return if begins {
            reads.union(apply::existence_reads(spec))
        } else {
            reads
        };
    }
    // The ability of an emblem or of a card in a graveyard exists always, and each part finds its
    // set by its filter. The card table lets an emblem's have several parts only when nothing in
    // their layers writes what the filter reads.
    let off_battlefield = if let super::Target::Emblem { .. } = a.target {
        Some(super::emblems::ability_of(t, a))
    } else if let super::Target::Graveyard { slot, .. } = a.target {
        Some(super::graveyards::ability_of(s, t, a, slot))
    } else {
        None
    };
    if let Some(ability) = off_battlefield {
        let Some(spec) = ability.layer() else {
            unreachable!("the recompute lists the static abilities that have a layer effect");
        };
        return apply::existence_reads(spec).union(apply::amount_reads(spec, a.change));
    }
    let Some((from, first)) = a.from else {
        return Characteristics::NONE;
    };
    let ability = super::static_ability_of(s, t, from, a);
    let Some(spec) = ability.layer() else {
        unreachable!("the recompute lists the static abilities that have a layer effect");
    };
    let mut reads = apply::amount_reads(spec, a.change);
    // A later part applies to the set its first part found ([`Begun`]), whatever its
    // permanent has lost since and whatever its filter would find now.
    if first {
        reads = reads.union(apply::existence_reads(spec));
    }
    reads
}
