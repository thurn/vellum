//! Whether the targets an activated ability may choose leave a cost its player can pay, where they
//! change it, as "Abilities your opponents activate that target a Merfolk you control cost {2}
//! more to activate." and "This ability costs {1} less to activate for each color of the creature
//! it targets." do.
//!
//! Every target is chosen before the total cost is found (see CR 601.2c, see CR 601.2f), so the
//! changes of all of them count together. Each question asked before the last target is chosen is
//! answered by looking for one legal choice of every target still to come ([`Completions`]) that
//! leaves the cost payable. The offer to activate, the modes, X, the number of targets and each
//! target ask it in the same way, so a player who is offered one is never left with no answer to
//! the next.
//!
//! Implements: none. Finds what an activation's targets can add to its cost and take off it.

use std::cell::Cell;

use vellum_card::ModePicks;
use vellum_kernel::UnsignedNumber as _;

use crate::card::Ability;
use crate::continuous::ability_cost::{ActivationPrices, may_be_aimed};
use crate::continuous::spell_cost::Raise;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Queue as _};
use crate::state::{CastKind, CastStep, Casting, StackEntry, State};
use crate::table::GameTable;

use super::super::costs::{Payability, total_cost, with_aimed_increase};
use super::super::modal;
use super::completion::{Completions, Need, Prices};
use super::costs::{Current, Needs, effect_of, raised};
use super::{Itself, TargetSet};

/// How the targets change the least that `ability` of the object in `slot` can cost `player`, over
/// the legal choices of all of its targets and modes, with `x` as its X: the change that leaves the
/// least of what `generic` makes of it, the generic mana of the total cost. No change, and no
/// search, for an ability whose targets change nothing.
#[cold]
#[inline(never)]
pub(in crate::casting) fn cheapest<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    ability: &Ability,
    x: u64,
    generic: &dyn Fn(Raise) -> u8,
) -> Result<Raise, Full> {
    let Some(prices) = ActivationPrices::of(s, t, player, slot, ability) else {
        return Ok(Raise::NONE);
    };
    let of = |needs: Vec<Need>| least_of(s, t, prices, needs, (player, slot, x), generic);
    let itself = Itself::default();
    let mut needs = Needs::of_ability(s, t, (player, itself, x));
    let modal = match ability.targets_or_modes() {
        Ok(specs) => {
            needs.add(specs, effect_of(ability))?;
            return Ok(of(needs.found)?.unwrap_or(Raise::NONE));
        }
        Err(modal) => modal,
    };
    let bounds = modal::mode_bounds(s, t, modal, player, itself);
    let source = Some(s.object_ref(slot));
    let legal = modal::legal_modes(s, t, modal, player, itself, x, source);
    let mut best: Option<Raise> = None;
    modal::can_finish(
        modal,
        ModePicks::default(),
        legal,
        bounds,
        &mut |picks: ModePicks| {
            let mut needs = Needs::of_ability(s, t, (player, itself, x));
            for mode in modal.chosen(picks) {
                needs.add(mode.targets, Some(mode.effect))?;
            }
            if let Some(found) = of(needs.found)?
                && best.is_none_or(|best| generic(found) < generic(best))
            {
                best = Some(found);
            }
            // Every choice of modes is looked at until one costs no generic mana.
            Ok(best.is_some_and(|best| generic(best) == 0))
        },
    )?;
    Ok(best.unwrap_or(Raise::NONE))
}

/// [`cheapest`] of the targets that `needs` ask for: none if they can't all be chosen.
fn least_of<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    prices: ActivationPrices<'_, L>,
    needs: Vec<Need>,
    (player, slot, x): (Seat, L::Slot, u64),
    generic: &dyn Fn(Raise) -> u8,
) -> Result<Option<Raise>, Full> {
    let limit = Cell::new(0);
    let mut payable = |raise| Ok(generic(raise) <= limit.get());
    let chooser = (
        player,
        Itself::default(),
        x,
        Some(s.object_ref(slot)),
        s.words_of(slot),
    );
    let prices = Prices::Activation(prices);
    let mut search = Completions::of(s, t, prices, needs, chooser, &mut payable);
    // No choice costs less than this, and mostly one costs no more.
    let mut low = generic(search.bound());
    limit.set(low);
    if let Some(found) = search.cheap()? {
        return Ok(Some(found));
    }
    limit.set(u8::MAX);
    let Some(mut best) = search.cheap()? else {
        return Ok(None);
    };
    // One choice costs at most `generic(best)`, and none costs as little as `low`.
    while generic(best) - low > 1 {
        let middle = low + (generic(best) - low) / 2;
        limit.set(middle);
        match search.cheap()? {
            Some(found) => best = found,
            None => low = middle,
        }
    }
    Ok(Some(best))
}

/// Whether the targets of the activation `c` of `entry`, on top of the stack, may change its cost.
#[inline]
pub(in crate::casting) fn may_price<L: Layout>(
    t: &GameTable,
    c: &Casting<L>,
    entry: &StackEntry<L>,
) -> bool {
    c.kind == CastKind::Activation
        && t.can(crate::table::Capability::AbilityCostReduction)
        && (entry.ability_in(t)).is_some_and(|ability| may_be_aimed(t, ability))
}

/// The changes that the targets of `entry`, an activation on top of the stack, make to its cost.
/// None where they make none, or where its source is gone, which nothing reads then.
fn prices_of<'a, L: Layout>(
    s: &'a State<L>,
    t: &'a GameTable,
    c: &Casting<L>,
    entry: &'a StackEntry<L>,
) -> Option<(&'a Ability, ActivationPrices<'a, L>)> {
    if !may_price(t, c, entry) {
        return None;
    }
    let ability = entry.ability_in(t)?;
    let source = entry.source().filter(|&source| s.is_current(source))?;
    let prices = ActivationPrices::of(s, t, c.player, source.slot, ability)?;
    Some((ability, prices))
}

/// The targets that `entry` may still have with the modes `picks`: all of them, or those from the
/// one that `from` says on.
fn needs_of<'a, L: Layout>(
    s: &'a State<L>,
    t: &'a GameTable,
    c: &Casting<L>,
    entry: &StackEntry<L>,
    (ability, picks, x): (&Ability, ModePicks, u64),
    from: Option<Current>,
) -> Result<Vec<Need>, Full> {
    let mut needs = Needs::of_ability(s, t, (c.player, Itself::top(entry), x));
    needs.from = from.map(|current| (c.spec, current));
    match ability.targets_or_modes() {
        Ok(specs) => needs.add(specs, effect_of(ability))?,
        Err(modal) => {
            for mode in modal.chosen(picks) {
                needs.add(mode.targets, Some(mode.effect))?;
            }
        }
    }
    Ok(needs.found)
}

/// Whether the targets that `entry`, on top of the stack with none chosen yet, may have with the
/// modes `picks` and `x` as its X can be chosen so that `payable` accepts what they change of its
/// cost.
#[cold]
#[inline(never)]
pub(in crate::casting) fn some_payable<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
    entry: &StackEntry<L>,
    (picks, x): (ModePicks, u64),
    payable: &mut dyn FnMut(Raise) -> Result<bool, Full>,
) -> Result<bool, Full> {
    let Some((ability, prices)) = prices_of(s, t, c, entry) else {
        return payable(Raise::NONE);
    };
    let needs = needs_of(s, t, c, entry, (ability, picks, x), None)?;
    let itself = Itself::top(entry);
    let chooser = (c.player, itself, x, entry.source(), s.entry_words(entry));
    let prices = Prices::Activation(prices);
    Completions::of(s, t, prices, needs, chooser, payable).any()
}

/// Whether the player can pay for the activation `entry` on top of the stack, none of whose targets
/// are chosen yet, with the modes `picks` and some legal targets.
#[cold]
#[inline(never)]
pub(in crate::casting) fn picks_payable<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
    entry: &StackEntry<L>,
    picks: ModePicks,
) -> Result<bool, Full> {
    let payability = Payability::of(s, t, entry);
    let of = (picks, entry.x.to_u64());
    some_payable(s, t, c, entry, of, &mut |raise| {
        covers(s, t, c, entry, &payability, raise)
    })
}

/// Whether the player can pay for the activation `entry` on top of the stack once its targets
/// change its cost by `raise`.
fn covers<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
    entry: &StackEntry<L>,
    payability: &Payability<L>,
    raise: Raise,
) -> Result<bool, Full> {
    let c = &with_aimed_increase(s, t, c, raise.added)?;
    let cost = raised(total_cost(s, t, entry, c)?, raise.lowered());
    payability.covers(s, t, c, entry, cost)
}

/// The numbers of targets, from `least` to `most`, that the activation on top of the stack may
/// announce for the instance of "target" that `c` asks about: those with which some targets leave
/// its cost payable.
#[cold]
#[inline(never)]
pub(in crate::casting) fn payable_counts<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
    entry: &StackEntry<L>,
    least: u8,
    most: u8,
) -> Result<Vec<u8>, Full> {
    let Some((ability, prices)) = prices_of(s, t, c, entry) else {
        return Ok((least..=most).collect());
    };
    let (picks, x) = (s.entry_modes(entry), entry.x.to_u64());
    let chooser = (
        c.player,
        Itself::top(entry),
        x,
        entry.source(),
        s.entry_words(entry),
    );
    let payability = Payability::of(s, t, entry);
    let mut payable = |raise| covers(s, t, c, entry, &payability, raise);
    let mut chosen = entry.targets.as_slice().to_vec();
    let mut counts = Vec::new();
    for n in least..=most {
        let from = Some(Current::Exactly(n));
        let needs = needs_of(s, t, c, entry, (ability, picks, x), from)?;
        let prices = Prices::Activation(prices);
        if Completions::of(s, t, prices, needs, chooser, &mut payable).from(&mut chosen)? {
            counts.push(n);
        }
    }
    if counts.is_empty() {
        // The steps before this one leave some number payable. The question needs an answer
        // even where one of them is wrong.
        counts.push(least);
    }
    Ok(counts)
}

/// Removes from `set` the targets that the activation on top of the stack could not pay for were it
/// to choose them now, after those it has chosen and whatever it chooses next.
#[cold]
#[inline(never)]
pub(super) fn affordable<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
    entry: &StackEntry<L>,
    set: &mut TargetSet<L>,
) -> Result<(), Full> {
    let Some((ability, prices)) = prices_of(s, t, c, entry) else {
        return Ok(());
    };
    // The number of targets is asked for with what each of them may be.
    let current = if let CastStep::Target { left } = c.step {
        Current::Exactly(left.saturating_sub(1))
    } else {
        Current::AfterOne
    };
    let of = (ability, s.entry_modes(entry), entry.x.to_u64());
    let needs = needs_of(s, t, c, entry, of, Some(current))?;
    let itself = Itself::top(entry);
    let chooser = (c.player, itself, of.2, entry.source(), s.entry_words(entry));
    let payability = Payability::of(s, t, entry);
    let mut payable = |raise| covers(s, t, c, entry, &payability, raise);
    let prices = Prices::Activation(prices);
    let mut search = Completions::of(s, t, prices, needs, chooser, &mut payable);
    let mut chosen = entry.targets.as_slice().to_vec();
    for target in set.targets(s, c.spec) {
        if !search.after(target, &mut chosen)? {
            set.remove(target);
        }
    }
    Ok(())
}

/// The objects that `entry` targets.
pub(in crate::casting) fn chosen_objects<L: Layout>(entry: &StackEntry<L>) -> Vec<L::Slot> {
    (entry.targets.iter())
        .filter_map(|target| target.as_object())
        .map(|target| target.slot)
        .collect()
}
