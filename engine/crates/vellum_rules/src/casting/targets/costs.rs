//! Targets whose choice would raise what the spell being cast costs past what its caster can
//! pay, as "Spells your opponents cast that target this creature cost {2} more to cast" does
//! ([`vellum_card::Filter::Targets`] in a rule that changes spell costs). The total cost is
//! determined after the targets are announced (see [CR 601.2f]), and the caster must pay it
//! (see [CR 601.2h]): "The player pays the total cost." An announcement that leaves it
//! unpayable would be an illegal action (see CR 601.2), so such a target is not offered, and
//! a spell with no target that leaves it payable is not offered at all.
//!
//! Implements: none. Offers only the targets whose cost the caster can pay.
//!
//! [CR 601.2f]: https://yawgatog.com/resources/magic-rules/#R6012f
//! [CR 601.2h]: https://yawgatog.com/resources/magic-rules/#R6012h

use crate::bitboard::Bitboard;
use crate::card::{Ability, Face, ManaCost, SpecIx, TargetSpec, Words};
use crate::continuous::spell_cost::{target_raise, targets_only_raise};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Queue};
use crate::state::{CastStep, Casting, ObjectRef, StackEntry, StackItem, State, TARGETS, Target};
use crate::table::{Capability, GameTable};
use vellum_card::mana::{HybridCounts as _, SymbolCount};
use vellum_kernel::UnsignedNumber;

use super::{Itself, TargetSet, candidates_through, paid, printed_on};

/// One required target spec that still needs `left` targets chosen, together with the index
/// where its ability or chosen mode begins so `distinct` excludes only earlier targets of the
/// same group.
#[derive(Clone, Copy)]
struct SpecNeed {
    ix: SpecIx,
    spec: &'static TargetSpec,
    group_start: usize,
    left: u8,
}

/// Whether the game has a rule that changes a spell's cost by what the spell targets, so a
/// target choice is checked against what the caster can pay.
#[inline]
pub(in crate::casting) fn priced(t: &GameTable) -> bool {
    t.can(Capability::PricesByTargets)
}

/// Whether a spell with `ability`, which requires a target, may cost less for some targets than
/// for others, so that its cost before any is chosen doesn't say whether it can be cast.
#[inline]
pub(in crate::casting) fn may_fall(t: &GameTable, ability: Option<&Ability>) -> bool {
    priced(t)
        && !targets_only_raise(t)
        && ability.is_some_and(|a| a.targets().iter().any(|spec| spec.required() > 0))
}

/// Removes from `set` the targets the spell on top of the stack, being cast, could not pay
/// for were it to choose them for its `spec`th target, after the targets it has chosen.
/// When more required targets remain after this pick, a candidate is kept only if those
/// remaining picks also have a legal distinct completion the caster can pay for (see CR 601.2c,
/// CR 601.2f, and CR 601.2h).
#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "reads the cost of the face the spell is cast with"
)]
pub(super) fn affordable<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
    entry: &StackEntry<L>,
    set: &mut TargetSet<L>,
) -> Result<(), Full> {
    let StackItem::Spell { .. } = entry.item else {
        return affordable_activation(s, t, c, entry, set);
    };
    if !priced(t) {
        return Ok(());
    }
    let face = t.def(entry.card()).face(entry.face());
    let x = vellum_kernel::UnsignedNumber::to_u64(entry.x);
    let words = s.entry_words(entry);
    let chosen = Queue::as_slice(&entry.targets);
    let itself = Itself::top(entry);
    let now = target_raise(s, t, c.player, itself.spell, face, x, chosen)?;
    let cost = super::super::costs::total_cost(s, t, entry, c)?;
    let payability = super::super::costs::Payability::of(s, t, entry);
    let only_raise = targets_only_raise(t);
    let mut needs: [Option<SpecNeed>; TARGETS] = [None; TARGETS];
    let need_count = remaining_needs(s, t, c, entry, &mut needs);
    let mut check_raise = |raise: i64| -> Result<bool, Full> {
        let delta = raise - now;
        // The cost before a target is chosen was payable only where no target lowers it.
        if delta <= 0 && only_raise {
            return Ok(true);
        }
        payability.covers(s, t, c, entry, raised(cost, delta))
    };
    let mut with: L::Queue<Target<L>, TARGETS> = entry.targets.clone();
    let mut pays = |target: Target<L>| -> Result<bool, Full> {
        with.push(target)?;
        let ok = if need_count == 0 {
            let raise = target_raise(
                s,
                t,
                c.player,
                itself.spell,
                face,
                x,
                Queue::as_slice(&with),
            )?;
            check_raise(raise)?
        } else {
            has_payable_completion(
                s,
                t,
                face,
                c.player,
                itself,
                x,
                entry.source(),
                words,
                only_raise,
                &mut with,
                &needs[..need_count],
                &mut check_raise,
            )?
        };
        with.pop();
        Ok(ok)
    };
    let mut objects = Bitboard::EMPTY;
    for slot in set.objects.sorted(|slot| slot) {
        if pays(Target::object(c.spec, s.object_ref(slot)))? {
            objects.insert(slot);
        }
    }
    set.objects = objects;
    for player in set.players.in_seat_order() {
        if !pays(Target::player(c.spec, player))? {
            set.players.remove(player);
        }
    }
    let mut abilities = set.abilities;
    while abilities != 0 {
        let place = usize::try_from(abilities.trailing_zeros()).expect("a bit in a u64");
        abilities &= !(1 << place);
        if !pays(Target::ability(c.spec, place))? {
            set.abilities &= !(1 << place);
        }
    }
    Ok(())
}

/// [`affordable`] for an activated ability whose cost some target lowers: an object whose
/// choice leaves the cost unpayable is not offered.
#[cold]
#[inline(never)]
fn affordable_activation<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
    entry: &StackEntry<L>,
    set: &mut TargetSet<L>,
) -> Result<(), Full> {
    let (Some(ability), Some(source)) = (entry.ability_in(t), entry.source()) else {
        return Ok(());
    };
    if !crate::continuous::ability_cost::may_be_aimed(t, ability) || !s.is_current(source) {
        return Ok(());
    }
    let less = |target: L::Slot| {
        crate::continuous::ability_cost::aimed_reduction(
            s,
            t,
            c.player,
            source.slot,
            ability,
            target,
        )
    };
    if set
        .objects
        .sorted(|slot| slot)
        .into_iter()
        .all(|slot| less(slot) == 0)
    {
        return Ok(());
    }
    let cost = super::super::costs::total_cost(s, t, entry, c)?;
    let payability = super::super::costs::Payability::of(s, t, entry);
    let mut objects = Bitboard::EMPTY;
    for slot in set.objects.sorted(|slot| slot) {
        let lowered = raised(cost, -i64::from(less(slot)));
        if payability.covers(s, t, c, entry, lowered)? {
            objects.insert(slot);
        }
    }
    set.objects = objects;
    Ok(())
}

/// Whether a spell not yet cast, with `ability`, has a legal distinct assignment for all of
/// its required target specs that leaves the cost `payable` says it can pay with the raise
/// those targets bring (see CR 601.2c, CR 601.2f, and CR 601.2h).
#[cold]
#[inline(never)]
#[allow(clippy::too_many_arguments)]
pub(in crate::casting) fn some_payable<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    ability: Option<&Ability>,
    face: &Face,
    you: Seat,
    itself: Itself<L>,
    x: u64,
    payable: &mut dyn FnMut(i64) -> Result<bool, Full>,
) -> Result<bool, Full> {
    let Some(specs) = ability.map(Ability::targets) else {
        return Ok(true);
    };
    let mut needs: [Option<SpecNeed>; TARGETS] = [None; TARGETS];
    let mut need_count = 0;
    for (i, spec) in specs.iter().enumerate() {
        let required = u8::try_from(paid::required(s, t, spec, itself, x)).unwrap_or(u8::MAX);
        if required > 0 && need_count < TARGETS {
            needs[need_count] = Some(SpecNeed {
                ix: SpecIx::new(u8::try_from(i).expect("target spec index fits u8")),
                spec,
                group_start: 0,
                left: required,
            });
            need_count += 1;
        }
    }
    if need_count == 0 {
        // The cost of a spell that may need a target was not checked before this
        // ([`may_fall`]), and it turned out to need none.
        return if specs.iter().any(|spec| spec.required() > 0) {
            payable(0)
        } else {
            Ok(true)
        };
    }
    let words = printed_on(s, itself, None);
    let only_raise = targets_only_raise(t);
    let mut chosen: L::Queue<Target<L>, TARGETS> = Default::default();
    has_payable_completion(
        s,
        t,
        face,
        you,
        itself,
        x,
        None,
        words,
        only_raise,
        &mut chosen,
        &needs[..need_count],
        payable,
    )
}

/// Fills `out` with the required target specs that remain after choosing one more target for
/// `c.spec`, returning how many entries were written.
fn remaining_needs<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
    entry: &StackEntry<L>,
    out: &mut [Option<SpecNeed>; TARGETS],
) -> usize {
    let mut count = 0;
    let left_after_this = if let CastStep::Target { left } = c.step {
        left.saturating_sub(1)
    } else {
        0
    };
    let Some(ability) = entry.ability_in(t) else {
        return 0;
    };
    let itself = Itself::top(entry);
    let mut push_group = |specs: &'static [TargetSpec], start: usize| {
        for (offset, spec) in specs.iter().enumerate() {
            let abs = start + offset;
            if abs < c.spec.index() {
                continue;
            }
            let left = if abs == c.spec.index() {
                left_after_this
            } else {
                u8::try_from(paid::required(s, t, spec, itself, entry.x.to_u64()))
                    .unwrap_or(u8::MAX)
            };
            if left > 0 && count < TARGETS {
                out[count] = Some(SpecNeed {
                    ix: SpecIx::new(u8::try_from(abs).expect("target spec index fits u8")),
                    spec,
                    group_start: start,
                    left,
                });
                count += 1;
            }
        }
    };
    match ability.targets_or_modes() {
        Ok(specs) => push_group(specs, 0),
        Err(modal) => {
            let mut start = 0;
            for mode in modal.chosen(s.entry_modes(entry)) {
                push_group(mode.targets, start);
                start += mode.targets.len();
            }
        }
    }
    count
}

/// Searches for a legal distinct assignment for `needs` after `chosen` whose total target cost
/// change satisfies `payable`.
#[allow(clippy::too_many_arguments)]
fn has_payable_completion<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    face: &Face,
    you: Seat,
    itself: Itself<L>,
    x: u64,
    source: Option<ObjectRef<L>>,
    words: Words,
    only_raise: bool,
    chosen: &mut L::Queue<Target<L>, TARGETS>,
    needs: &[Option<SpecNeed>],
    payable: &mut dyn FnMut(i64) -> Result<bool, Full>,
) -> Result<bool, Full> {
    if only_raise && !Queue::as_slice(chosen).is_empty() {
        let raise = target_raise(s, t, you, itself.spell, face, x, Queue::as_slice(chosen))?;
        if !payable(raise)? {
            return Ok(false);
        }
    }
    let Some((&Some(need), rest)) = needs.split_first() else {
        let raise = target_raise(s, t, you, itself.spell, face, x, Queue::as_slice(chosen))?;
        return payable(raise);
    };
    let mut set = candidates_through(s, t, need.spec, you, itself, x, source, words);
    for &picked in Queue::as_slice(chosen) {
        let at = picked.spec().index();
        if at == need.ix.index()
            || (need.spec.distinct && (need.group_start..need.ix.index()).contains(&at))
        {
            set.remove(picked);
        }
    }
    let mut next_need = need;
    next_need.left -= 1;
    let mut try_target = |chosen: &mut L::Queue<Target<L>, TARGETS>, target: Target<L>| {
        chosen.push(target)?;
        let found = if next_need.left > 0 {
            let mut sub: [Option<SpecNeed>; TARGETS] = [None; TARGETS];
            sub[0] = Some(next_need);
            let len = (1 + rest.len()).min(TARGETS);
            for (dst, &src) in sub[1..len].iter_mut().zip(rest) {
                *dst = src;
            }
            has_payable_completion(
                s,
                t,
                face,
                you,
                itself,
                x,
                source,
                words,
                only_raise,
                chosen,
                &sub[..len],
                payable,
            )?
        } else {
            has_payable_completion(
                s, t, face, you, itself, x, source, words, only_raise, chosen, rest, payable,
            )?
        };
        chosen.pop();
        Ok(found)
    };
    for slot in set.objects.sorted(|slot| slot) {
        if try_target(chosen, Target::object(need.ix, s.object_ref(slot)))? {
            return Ok(true);
        }
    }
    for player in set.players.in_seat_order() {
        if try_target(chosen, Target::player(need.ix, player))? {
            return Ok(true);
        }
    }
    let mut abilities = set.abilities;
    while abilities != 0 {
        let place = usize::try_from(abilities.trailing_zeros()).expect("a bit in a u64");
        abilities &= !(1 << place);
        if try_target(chosen, Target::ability(need.ix, place))? {
            return Ok(true);
        }
    }
    Ok(false)
}

/// `cost`, a total cost, with `raise` generic mana more, or less where it is negative.
pub(in crate::casting) fn raised<N: UnsignedNumber, S: SymbolCount>(
    mut cost: ManaCost<N, S>,
    mut raise: i64,
) -> ManaCost<N, S> {
    if cost.hybrid.has_monocolored() {
        if raise < 0 {
            return crate::mana::paying_generic(cost, raise.unsigned_abs());
        }
        let (symbols, rest) = cost.hybrid.monocolored().raised(raise.unsigned_abs());
        cost.hybrid = cost.hybrid.with_monocolored(symbols);
        raise = i64::try_from(rest).unwrap_or(i64::MAX);
    }
    cost.generic = add(cost.generic, raise);
    cost
}

/// `generic` changed by `raise`, at least zero.
fn add<N: UnsignedNumber>(generic: N, raise: i64) -> N {
    let total = i64::try_from(generic.to_u64())
        .unwrap_or(i64::MAX)
        .saturating_add(raise);
    N::saturating_from_i64(total.max(0))
}
