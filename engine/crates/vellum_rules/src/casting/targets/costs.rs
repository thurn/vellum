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
use crate::card::{Ability, Face, ManaCost, SpecIx, TargetSpec};
use crate::continuous::spell_cost::{Raise, TargetPrices, targets_only_raise};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Queue as _};
use crate::state::{CastStep, Casting, StackEntry, StackItem, State};
use crate::table::{Capability, GameTable};
use vellum_card::mana::{HybridCounts as _, SymbolCount};
use vellum_card::{Modal, ModePicks};
use vellum_kernel::UnsignedNumber;
use vellum_kernel::layout::PaymentCost;

use super::super::costs::{Payability, total_cost};
use super::super::steps::top;
use super::super::{cost_choice, modal, reduced, splice};
use super::completion::{Completions, Need};
use super::{Itself, TargetSet, paid, printed_on};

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
    let x = entry.x.to_u64();
    let itself = Itself::top(entry);
    let prices = TargetPrices::of(
        s,
        t,
        c.player,
        (itself.spell, itself.increased),
        face,
        itself.costs(),
        x,
    )?;
    let only_raise = targets_only_raise(t);
    // The cost before a target is chosen was payable only where no target lowers it.
    if prices.is_empty() && only_raise {
        return Ok(());
    }
    let mut chosen = entry.targets.as_slice().to_vec();
    let now = prices.raise(&chosen);
    let check = RaiseCheck::of(s, t, c, entry)?;
    let mut payable = |raise: Raise| -> Result<bool, Full> {
        let delta = raise.mana - now.mana;
        if delta <= 0 && raise.life <= now.life && only_raise {
            return Ok(true);
        }
        check.covers(Raise {
            mana: delta,
            life: raise.life,
        })
    };
    if prices.is_empty() {
        // The options offered already leave every later spec something to choose.
        if !payable(Raise::NONE)? {
            *set = TargetSet {
                objects: Bitboard::EMPTY,
                players: crate::PlayerSet::NOBODY,
                abilities: 0,
            };
        }
        return Ok(());
    }
    let needs = remaining_needs(s, t, c, entry);
    let words = s.entry_words(entry);
    let source = entry.source();
    let mut completions = Completions::of(
        s,
        t,
        prices,
        needs,
        (c.player, itself, x, source, words),
        &mut payable,
    );
    let mut refused = Vec::new();
    for target in set.targets(s, c.spec) {
        if !completions.after(target, &mut chosen)? {
            refused.push(target);
        }
    }
    for target in refused {
        set.remove(target);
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
    // A player and an ability are no object a reduction reads, so they cost the whole of it.
    let others = !set.players.is_empty() || set.abilities != 0;
    if others && !payability.covers(s, t, c, entry, cost)? {
        set.players = vellum_kernel::PlayerSet::NOBODY;
        set.abilities = 0;
    }
    Ok(())
}

/// Whether a spell not yet cast, with `ability`, whose targets can all be chosen
/// ([`super::targetable`]), has a legal distinct assignment for all of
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
    payable: &mut dyn FnMut(Raise) -> Result<bool, Full>,
) -> Result<bool, Full> {
    let Some(ability) = ability else {
        return Ok(true);
    };
    let specs = match ability.targets_or_modes() {
        Ok(specs) => specs,
        Err(modal) => return modal_payable(s, t, modal, face, you, itself, x, payable),
    };
    let mut needs = Vec::new();
    for (i, spec) in specs.iter().enumerate() {
        let required = u8::try_from(paid::required(s, t, spec, itself, x)).unwrap_or(u8::MAX);
        if required > 0 {
            needs.push(Need {
                ix: SpecIx::new(u8::try_from(i).expect("target spec index fits u8")),
                spec,
                group_start: 0,
                left: required,
            });
        }
    }
    if needs.is_empty() {
        // The cost of a spell that may need a target was not checked before this
        // ([`may_fall`]), and it turned out to need none.
        return if specs.iter().any(|spec| spec.required() > 0) {
            payable(Raise::NONE)
        } else {
            Ok(true)
        };
    }
    let prices = TargetPrices::of(
        s,
        t,
        you,
        (itself.spell, itself.increased),
        face,
        itself.costs(),
        x,
    )?;
    if prices.is_empty() {
        // Every choice leaves the cost as it is, and the caller found that there is one.
        return payable(Raise::NONE);
    }
    let words = printed_on(s, itself, None);
    Completions::of(s, t, prices, needs, (you, itself, x, None, words), payable).any()
}

/// [`some_payable`] for a modal spell whose modes are not chosen yet: whether some modes it may
/// choose have legal targets that leave its cost payable. An entwined spell chooses every mode
/// (see CR 702.42a).
#[cold]
#[inline(never)]
#[allow(clippy::too_many_arguments)]
fn modal_payable<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    modal: &Modal,
    face: &Face,
    you: Seat,
    itself: Itself<L>,
    x: u64,
    payable: &mut dyn FnMut(Raise) -> Result<bool, Full>,
) -> Result<bool, Full> {
    let entwined = (itself.cast).is_some_and(|(_, costs)| modal::entwines(face, costs));
    let min = if entwined {
        modal::every_mode(modal)
    } else {
        modal::mode_bounds(s, t, modal, you, itself).0
    };
    let legal = modal::legal_modes(s, t, modal, you, itself, x, None);
    modal::can_finish(modal, ModePicks::default(), legal, min, &mut |picks| {
        modes_payable(s, t, modal, picks, face, you, itself, x, payable)
    })
}

/// [`some_payable`] for a modal spell with the modes `picks`.
#[cold]
#[inline(never)]
#[allow(clippy::too_many_arguments)]
pub(in crate::casting) fn modes_payable<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    modal: &Modal,
    picks: ModePicks,
    face: &Face,
    you: Seat,
    itself: Itself<L>,
    x: u64,
    payable: &mut dyn FnMut(Raise) -> Result<bool, Full>,
) -> Result<bool, Full> {
    let mut needs = Vec::new();
    let mut start = 0;
    for mode in modal.chosen(picks) {
        for (i, spec) in mode.targets.iter().enumerate() {
            let left = u8::try_from(paid::required(s, t, spec, itself, x)).unwrap_or(u8::MAX);
            if left > 0 {
                needs.push(Need {
                    ix: SpecIx::new(u8::try_from(start + i).expect("target spec index fits u8")),
                    spec,
                    group_start: start,
                    left,
                });
            }
        }
        start += mode.targets.len();
    }
    if needs.is_empty() {
        return Ok(true);
    }
    let prices = TargetPrices::of(
        s,
        t,
        you,
        (itself.spell, itself.increased),
        face,
        itself.costs(),
        x,
    )?;
    if prices.is_empty() {
        return payable(Raise::NONE);
    }
    let words = printed_on(s, itself, None);
    Completions::of(s, t, prices, needs, (you, itself, x, None, words), payable).any()
}

/// [`some_payable`] for the spell `entry`, on top of the stack with no target chosen yet: of the
/// modes it has chosen, if any, with `x` as its X.
#[cold]
#[inline(never)]
pub(in crate::casting) fn entry_payable<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    entry: &StackEntry<L>,
    face: &Face,
    x: u64,
    payable: &mut dyn FnMut(Raise) -> Result<bool, Full>,
) -> Result<bool, Full> {
    let (you, itself, ability) = (entry.controller(), Itself::top(entry), entry.ability_in(t));
    let picks = s.entry_modes(entry);
    match ability.and_then(Ability::modes) {
        Some(modal) if !picks.is_empty() => {
            // A spell that costs nothing more for its targets still has to be paid for.
            Ok(payable(Raise::NONE)?
                && modes_payable(s, t, modal, picks, face, you, itself, x, payable)?)
        }
        Some(_) => Ok(
            payable(Raise::NONE)? && some_payable(s, t, ability, face, you, itself, x, payable)?
        ),
        None if ability.is_some_and(|a| a.targets().iter().any(|spec| spec.required() > 0)) => {
            some_payable(s, t, ability, face, you, itself, x, payable)
        }
        None => payable(Raise::NONE),
    }
}

/// Whether some legal targets of the spell `entry`, on top of the stack with none chosen yet,
/// leave its cost payable with what the casting `c` has chosen. True, after one test, in a game
/// with no rule that prices a spell by its targets.
#[inline]
pub(in crate::casting) fn leaves_targets<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
    entry: &StackEntry<L>,
) -> Result<bool, Full> {
    if !priced(t) || entry.spell().is_none() {
        return Ok(true);
    }
    leaves_priced_targets(s, t, c, entry, None)
}

/// [`leaves_targets`] in a game with such a rule, of the modes `picks` where they are given.
#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "reads the cost of the face the spell is cast with"
)]
pub(in crate::casting) fn leaves_priced_targets<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
    entry: &StackEntry<L>,
    picks: Option<ModePicks>,
) -> Result<bool, Full> {
    let face = t.def(entry.card()).face(entry.face());
    let x = entry.x.to_u64();
    let check = RaiseCheck::of(s, t, c, entry)?;
    let modal = entry.ability_in(t).and_then(Ability::modes);
    // The spell's own targets and those of the cards spliced onto it are chosen together.
    if let Some(spell) = entry.spell()
        && modal.is_none()
        && splice::has_spliced(s, t, spell.slot)
    {
        let first = Casting {
            spec: SpecIx::default(),
            ..*c
        };
        let least = super::super::steps::target_spec(s, t, entry, first.spec)
            .map_or(0, |spec| paid::required(s, t, spec, Itself::top(entry), x));
        let least = u8::try_from(least).unwrap_or(u8::MAX);
        return completes_with(s, t, &first, entry, least);
    }
    if let (Some(picks), Some(modal)) = (picks, modal) {
        let itself = Itself::top(entry);
        let pays = &mut |raise| check.covers(raise);
        return modes_payable(s, t, modal, picks, face, c.player, itself, x, pays);
    }
    entry_payable(s, t, entry, face, x, &mut |raise| check.covers(raise))
}

/// The life the targets chosen for the spell on top of the stack add to its cost, once all of
/// them are: 0 for an ability.
#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "reads the cost of the face the spell is cast with"
)]
pub(in crate::casting) fn life_added<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
) -> Result<u8, Full> {
    let entry = top(s);
    if entry.spell().is_none() {
        return Ok(0);
    }
    let face = t.def(entry.card()).face(entry.face());
    let (x, itself) = (entry.x.to_u64(), Itself::top(entry));
    let prices = TargetPrices::of(
        s,
        t,
        c.player,
        (itself.spell, itself.increased),
        face,
        itself.costs(),
        x,
    )?;
    Ok(prices.raise(entry.targets.as_slice()).life)
}

/// What the check of a raised cost of the spell being cast reads, found once for its targets.
struct RaiseCheck<'a, L: Layout> {
    s: &'a State<L>,
    t: &'a GameTable,
    c: Casting<L>,
    entry: &'a StackEntry<L>,
    payability: Payability<L>,
    /// The total cost without the raise, or `None` while a choice of costs is still to be made
    /// after the targets, as each alternative has its own.
    cost: Option<PaymentCost<L>>,
}

impl<'a, L: Layout> RaiseCheck<'a, L> {
    fn of(
        s: &'a State<L>,
        t: &'a GameTable,
        c: &Casting<L>,
        entry: &'a StackEntry<L>,
    ) -> Result<Self, Full> {
        let cost = if cost_choice::pending(s, t, c) {
            None
        } else {
            Some(total_cost(s, t, entry, c)?)
        };
        Ok(RaiseCheck {
            s,
            t,
            c: *c,
            entry,
            payability: Payability::of(s, t, entry),
            cost,
        })
    }

    /// Whether the caster can pay the total cost with `raise` added, choosing any alternative of
    /// a choice of costs still to be made.
    fn covers(&self, raise: Raise) -> Result<bool, Full> {
        let (s, t, entry) = (self.s, self.t, self.entry);
        let mut c = Casting {
            target_life: raise.life,
            ..self.c
        };
        if let Some(cost) = self.cost {
            if (self.payability).covers(s, t, &c, entry, raised(cost, raise.mana))? {
                return Ok(true);
            }
            // The permanent that reduces the cost is chosen after the targets.
            return Ok(t.can(Capability::UsesPermanentToCast)
                && reduced::pays(s, t, &c, entry, raise.mana)?);
        }
        let itself = entry.object().expect("a spell's card").slot;
        let words = s.entry_words(entry);
        for (index, cost) in (0u8..).zip(cost_choice::of_entry(t, entry)) {
            if !cost_choice::parts_payable(s, t, c.player, itself, cost, words) {
                continue;
            }
            c.choose_cost(index);
            let total = raised(total_cost(s, t, entry, &c)?, raise.mana);
            if self.payability.covers(s, t, &c, entry, total)? {
                return Ok(true);
            }
        }
        Ok(false)
    }
}

/// The required target specs that remain after choosing one more target for `c.spec`.
fn remaining_needs<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
    entry: &StackEntry<L>,
) -> Vec<Need> {
    let mut needs = Vec::new();
    let left_after_this = if let CastStep::Target { left } = c.step {
        left.saturating_sub(1)
    } else {
        0
    };
    let Some(ability) = entry.ability_in(t) else {
        return needs;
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
            if left > 0 {
                needs.push(Need {
                    ix: SpecIx::new(u8::try_from(abs).expect("target spec index fits u8")),
                    spec,
                    group_start: start,
                    left,
                });
            }
        }
    };
    let mut start = 0;
    match ability.targets_or_modes() {
        Ok(specs) => {
            push_group(specs, 0);
            start = specs.len();
        }
        Err(modal) => {
            for mode in modal.chosen(s.entry_modes(entry)) {
                push_group(mode.targets, start);
                start += mode.targets.len();
            }
        }
    }
    // The targets of the cards spliced onto it follow its own (see CR 702.47d).
    if t.can(Capability::Splice) {
        for specs in splice::spliced_targets(s, t, entry) {
            push_group(specs, start);
            start += specs.len();
        }
    }
    needs
}

/// The most targets, from `least` to `most`, the spell on top of the stack may announce for its
/// `spec`th target: the largest number for which some targets, with those it needs besides, leave
/// its cost payable. One number is checked for all of them together, as two creatures may each
/// cost life that its caster has only once. The least is always offered.
#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "reads the cost of the face the spell is cast with"
)]
pub(in crate::casting) fn payable_most<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
    entry: &StackEntry<L>,
    least: u8,
    most: u8,
) -> Result<u8, Full> {
    if entry.spell().is_none() {
        return Ok(most);
    }
    for n in (least + 1..=most).rev() {
        if completes_with(s, t, c, entry, n)? {
            return Ok(n);
        }
    }
    Ok(least)
}

/// Whether `n` targets for the `spec`th target of the spell `entry`, with every target it needs
/// after them, can be chosen so that its cost is payable.
#[allow(
    clippy::disallowed_methods,
    reason = "reads the cost of the face the spell is cast with"
)]
fn completes_with<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
    entry: &StackEntry<L>,
    n: u8,
) -> Result<bool, Full> {
    let face = t.def(entry.card()).face(entry.face());
    let (itself, x) = (Itself::top(entry), entry.x.to_u64());
    let prices = TargetPrices::of(
        s,
        t,
        c.player,
        (itself.spell, itself.increased),
        face,
        itself.costs(),
        x,
    )?;
    let mut chosen = entry.targets.as_slice().to_vec();
    let now = prices.raise(&chosen);
    let check = RaiseCheck::of(s, t, c, entry)?;
    // The step of a casting with one more to choose, which leaves `n` after it.
    let probe = Casting {
        step: CastStep::Target {
            left: n.saturating_add(1),
        },
        ..*c
    };
    let needs = remaining_needs(s, t, &probe, entry);
    let chooser = (c.player, itself, x, entry.source(), s.entry_words(entry));
    let mut payable = |raise: Raise| {
        check.covers(Raise {
            mana: raise.mana - now.mana,
            life: raise.life,
        })
    };
    Completions::of(s, t, prices, needs, chooser, &mut payable).from(&mut chosen)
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
