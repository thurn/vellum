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
use crate::continuous::spell_cost::{TargetPrices, targets_only_raise};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Queue as _};
use crate::state::{CastStep, Casting, StackEntry, StackItem, State};
use crate::table::{Capability, GameTable};
use vellum_card::mana::{HybridCounts as _, SymbolCount};
use vellum_kernel::UnsignedNumber;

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
    let prices = TargetPrices::of(s, t, c.player, itself.spell, face, itself.costs(), x)?;
    let only_raise = targets_only_raise(t);
    // The cost before a target is chosen was payable only where no target lowers it.
    if prices.is_empty() && only_raise {
        return Ok(());
    }
    let mut chosen = entry.targets.as_slice().to_vec();
    let now = prices.raise(&chosen);
    let cost = super::super::costs::total_cost(s, t, entry, c)?;
    let payability = super::super::costs::Payability::of(s, t, entry);
    let mut payable = |raise: i64| -> Result<bool, Full> {
        let delta = raise - now;
        if delta <= 0 && only_raise {
            return Ok(true);
        }
        payability.covers(s, t, c, entry, raised(cost, delta))
    };
    if prices.is_empty() {
        // The options offered already leave every later spec something to choose.
        if !payable(0)? {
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
    payable: &mut dyn FnMut(i64) -> Result<bool, Full>,
) -> Result<bool, Full> {
    let Some(specs) = ability.map(Ability::targets) else {
        return Ok(true);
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
            payable(0)
        } else {
            Ok(true)
        };
    }
    let prices = TargetPrices::of(s, t, you, itself.spell, face, itself.costs(), x)?;
    if prices.is_empty() {
        // Every choice leaves the cost as it is, and the caller found that there is one.
        return payable(0);
    }
    let words = printed_on(s, itself, None);
    Completions::of(s, t, prices, needs, (you, itself, x, None, words), payable).any()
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
    needs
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
