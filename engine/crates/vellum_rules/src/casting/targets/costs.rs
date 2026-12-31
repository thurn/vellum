//! Targets whose choice would raise what the spell being cast costs past what its caster can
//! pay, as "Spells your opponents cast that target this creature cost {2} more to cast" does
//! ([`vellum_card::Filter::Targets`] in a rule that changes spell costs). The total cost is
//! determined after the targets are announced (see [CR 601.2f]), and the caster must pay it
//! (see [CR 601.2h]): "The player pays the total cost." An announcement that leaves it
//! unpayable would be an illegal action (see CR 601.2), so such a target is not offered, and
//! a spell with no target that leaves it payable is not offered at all. Where a target may lower
//! the cost, as "Spells you cast cost {1} less to cast for each target" does, a spell is offered
//! if some modes, with the targets it may leave out among them, leave it payable.
//!
//! Implements: none. Offers only the targets whose cost the caster can pay.
//!
//! [CR 601.2f]: https://yawgatog.com/resources/magic-rules/#R6012f
//! [CR 601.2h]: https://yawgatog.com/resources/magic-rules/#R6012h

use crate::bitboard::Bitboard;
use crate::card::{Ability, Face, ManaCost, SpecIx, TargetSpec};
use crate::continuous::ability_cost::{aimed_increase, aimed_reduction, any_aimed_increase};
use crate::continuous::spell_cost::{Raise, TargetPrices, targets_only_raise};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Queue as _};
use crate::state::{CastKind, CastStep, Casting, StackEntry, StackItem, State};
use crate::table::{Capability, GameTable};
use vellum_card::mana::{HybridCounts as _, SymbolCount};
use vellum_card::{Behavior, Effect, Modal, ModePicks};
use vellum_kernel::UnsignedNumber;
use vellum_kernel::layout::PaymentCost;

use super::super::costs::{Payability, total_cost_raised, total_cost_with};
use super::super::steps::{target_spec, top};
use super::super::{cost_choice, divide, modal, reduced, splice, strive};
use super::completion::{Completions, Need};
use super::{Itself, TargetSet, aimed, paid, printed_on};

/// Whether the game has a rule that changes a spell's cost by what the spell targets, so a
/// target choice is checked against what the caster can pay.
#[inline]
pub(in crate::casting) fn priced(t: &GameTable) -> bool {
    t.can(Capability::PricesByTargets)
}

/// Whether [`affordable`] may leave a target out in this game: a rule or an ability's own words
/// may change what a spell or an activated ability costs by what it targets.
#[inline]
pub(super) fn may_filter(t: &GameTable) -> bool {
    priced(t) || t.can(Capability::AbilityCostReduction)
}

/// Whether some target may lower what a spell costs.
#[inline]
pub(in crate::casting) fn may_lower(t: &GameTable) -> bool {
    priced(t) && !targets_only_raise(t)
}

/// Whether a spell with `ability`, which can have a target, may cost less for some targets than
/// for others, so that its cost before any is chosen doesn't say whether it can be cast.
#[inline]
pub(in crate::casting) fn may_fall(t: &GameTable, ability: Option<&Ability>) -> bool {
    may_lower(t)
        && ability.is_some_and(|ability| match ability.targets_or_modes() {
            Ok(specs) => !specs.is_empty(),
            Err(modal) => modal.modes.iter().any(|mode| !mode.targets.is_empty()),
        })
}

/// Whether the caster can pay `cost`, the total cost of `entry` on top of the stack with none of
/// its targets chosen yet, as some legal targets would change it.
#[inline]
pub(in crate::casting) fn covers<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
    entry: &StackEntry<L>,
    payability: &Payability<L>,
    cost: PaymentCost<L>,
) -> Result<bool, Full> {
    if priced(t) && entry.spell().is_some() {
        leaves_priced_targets(s, t, c, entry, None)
    } else {
        payability.covers(s, t, c, entry, cost)
    }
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
    let itself =
        Itself::top(entry).for_flash(super::protected::announces_for_flash(s, t, c, entry));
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
    // The targets still to choose of this spec, this one among them.
    let (left, current) = if let CastStep::Target { left } = c.step {
        (left, Current::Exactly(left.saturating_sub(1)))
    } else {
        (0, Current::AfterOne)
    };
    let check = RaiseCheck::of(s, t, c, entry, left)?;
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
    let needs = remaining_needs(s, t, c, entry, face, current)?;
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

/// [`affordable`] for an activated ability whose cost some target changes: an object whose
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
    if c.kind != CastKind::Activation
        || !crate::continuous::ability_cost::may_be_aimed(t, ability)
        || !s.is_current(source)
    {
        return Ok(());
    }
    let raises = any_aimed_increase(t) || ability.cost().reads_target();
    let chosen = aimed::chosen_objects(entry);
    // Another target of this instance of "target", or one of a later instance, may lower the cost
    // that this one leaves as it is.
    let several = if let CastStep::Target { left } = c.step {
        left > 1
    } else {
        // The number of targets is asked for with what each of them may be.
        target_spec(s, t, entry, c.spec)
            .is_some_and(|spec| spec.count > 1 || spec.up_to_x || spec.up_to_amount.is_some())
    };
    let next = if several { c.spec } else { c.spec.next() };
    let to_come = aimed::reduction_to_come(s, t, c.player, entry, next, &chosen, entry.x.to_u64());
    let less = |target: L::Slot| {
        let targets: Vec<L::Slot> = chosen.iter().copied().chain([target]).collect();
        // Whether all of the targets are of one kind depends on this one and those after it.
        if ability.reduces_for_all_targets() {
            let x = entry.x.to_u64();
            return aimed::reduction_to_come(s, t, c.player, entry, next, &targets, x);
        }
        let now = aimed_reduction(s, t, c.player, source.slot, ability, &targets);
        now.max(to_come)
    };
    let more = |target: Option<L::Slot>| {
        if !raises {
            return 0;
        }
        let targets: Vec<L::Slot> = chosen.iter().copied().chain(target).collect();
        aimed_increase(s, t, c.player, source.slot, ability, &targets)
    };
    if set
        .objects
        .one_per_stack()
        .sorted(|slot| slot)
        .into_iter()
        .all(|slot| less(slot) == 0 && more(Some(slot)) == 0)
        && more(None) == 0
    {
        return Ok(());
    }
    let total = |more: u32| {
        let c = super::super::costs::with_aimed_increase(s, t, c, more)?;
        super::super::costs::total_cost(s, t, entry, &c)
    };
    let payability = super::super::costs::Payability::of(s, t, entry);
    let mut objects = Bitboard::EMPTY;
    for slot in set.objects.one_per_stack().sorted(|slot| slot) {
        let lowered = raised(total(more(Some(slot)))?, -i64::from(less(slot)));
        if payability.covers(s, t, c, entry, lowered)? {
            objects.insert(slot);
        }
    }
    set.objects = objects;
    // A player and an ability are no object a change reads, so only the targets chosen do.
    let others = !set.players.is_empty() || set.abilities != 0;
    let lowered = |cost| raised(cost, -i64::from(to_come));
    if others && !payability.covers(s, t, c, entry, lowered(total(more(None))?))? {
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
        return payable(Raise::NONE);
    };
    let mut needs = Needs::of(s, t, face, (you, itself, x));
    match ability.targets_or_modes() {
        Ok(specs) => needs.add(specs, effect_of(ability))?,
        Err(modal) => return modal_payable(s, t, modal, face, you, itself, x, payable),
    }
    needs_payable(needs, face, payable)
}

/// Whether some legal choice of the targets `needs` leaves the cost payable.
fn needs_payable<L: Layout>(
    needs: Needs<'_, L>,
    face: &Face,
    payable: &mut dyn FnMut(Raise) -> Result<bool, Full>,
) -> Result<bool, Full> {
    let (s, t) = (needs.s, needs.t);
    let (you, itself, x) = needs.chooser;
    if needs.found.is_empty() {
        return payable(Raise::NONE);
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
    Completions::of(
        s,
        t,
        prices,
        needs.found,
        (you, itself, x, None, words),
        payable,
    )
    .any()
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
    let (min, max) = if entwined {
        let every = modal::every_mode(modal);
        (every, every)
    } else {
        modal::mode_bounds(s, t, modal, you, itself)
    };
    let max = modal::most_tried(t, min, max);
    let legal = modal::legal_modes(s, t, modal, you, itself, x, None);
    modal::can_finish(
        modal,
        ModePicks::default(),
        legal,
        (min, max),
        &mut |picks| modes_payable(s, t, modal, picks, face, you, itself, x, payable),
    )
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
    let mut needs = Needs::of(s, t, face, (you, itself, x));
    for mode in modal.chosen(picks) {
        needs.add(mode.targets, Some(mode.effect))?;
    }
    needs_payable(needs, face, payable)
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
            modes_payable(s, t, modal, picks, face, you, itself, x, payable)
        }
        Some(_) | None => some_payable(s, t, ability, face, you, itself, x, payable),
    }
}

/// Whether some legal targets of the spell `entry`, on top of the stack with none chosen yet,
/// leave its cost payable with what the casting `c` has chosen: of the modes `picks` where they
/// are given.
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
    let check = RaiseCheck::of(s, t, c, entry, 0)?;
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
        return completes_with(s, t, &first, entry, Current::Whole);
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
    /// How many targets its own increase for each target counts beside those chosen.
    more: u8,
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
        more: u8,
    ) -> Result<Self, Full> {
        let cost = if cost_choice::pending(s, t, c) {
            None
        } else {
            Some(total_cost_with(s, t, entry, c, more)?)
        };
        Ok(RaiseCheck {
            s,
            t,
            c: *c,
            entry,
            payability: Payability::of(s, t, entry),
            more,
            cost,
        })
    }

    /// Whether the caster can pay the total cost with `raise` added, choosing any alternative of
    /// a choice of costs still to be made.
    fn covers(&self, raise: Raise) -> Result<bool, Full> {
        let (s, t, entry) = (self.s, self.t, self.entry);
        // More life than a casting can count ([`Raise::life`]): refused, never underpaid.
        if raise.life == u8::MAX {
            return Ok(false);
        }
        let mut c = Casting {
            target_life: raise.life,
            ..self.c
        };
        if let Some(cost) = self.cost {
            let cost = if raise.mana == 0 {
                cost
            } else {
                total_cost_raised(s, t, entry, &c, self.more, raise.mana)?
            };
            if (self.payability).covers(s, t, &c, entry, cost)? {
                return Ok(true);
            }
            // The permanent that reduces the cost is chosen after the targets.
            return Ok(t.can(Capability::UsesPermanentToCast)
                && reduced::pays(s, t, &c, entry, raise.mana)?);
        }
        for (index, cost) in (0u8..).zip(cost_choice::of_entry(t, entry)) {
            if !cost_choice::entry_can_pay(s, t, c.player, entry, cost) {
                continue;
            }
            c.choose_cost(index);
            let total = total_cost_raised(s, t, entry, &c, self.more, raise.mana)?;
            if self.payability.covers(s, t, &c, entry, total)? {
                return Ok(true);
            }
        }
        Ok(false)
    }
}

/// How many targets of the spec being announced are still to be chosen.
#[derive(Clone, Copy)]
enum Current {
    /// Exactly this many: their number is announced.
    Exactly(u8),
    /// Those left once one is chosen, whose number is still to be announced.
    AfterOne,
    /// All of them, whose number is still to be announced.
    Whole,
}

/// The targets that the spell `entry` may still have, from its `spec`th target on.
fn remaining_needs<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
    entry: &StackEntry<L>,
    face: &Face,
    current: Current,
) -> Result<Vec<Need>, Full> {
    let Some(ability) = entry.ability_in(t) else {
        return Ok(Vec::new());
    };
    let mut needs = Needs::of(s, t, face, (c.player, Itself::top(entry), entry.x.to_u64()));
    needs.from = Some((c.spec, current));
    match ability.targets_or_modes() {
        Ok(specs) => needs.add(specs, effect_of(ability))?,
        Err(modal) => {
            for mode in modal.chosen(s.entry_modes(entry)) {
                needs.add(mode.targets, Some(mode.effect))?;
            }
        }
    }
    // The targets of the cards spliced onto it follow its own (see CR 702.47d).
    if t.can(Capability::Splice) {
        for specs in splice::spliced_targets(s, t, entry) {
            needs.add(specs, None)?;
        }
    }
    Ok(needs.found)
}

/// The effect of `ability` that its targets are for, where it is data.
fn effect_of(ability: &Ability) -> Option<&'static Effect> {
    if let Behavior::Data(effect) = ability.body() {
        Some(effect)
    } else {
        None
    }
}

/// The targets a spell needs and may have, collected from one group of specs after another.
struct Needs<'a, L: Layout> {
    s: &'a State<L>,
    t: &'a GameTable,
    /// Who chooses them, for what, with which X.
    chooser: (Seat, Itself<L>, u64),
    /// Whether to count the targets it may leave out: only where one may lower the cost.
    optional: bool,
    /// Whether the spell costs more for each target beyond the first ([`strive`]). Its cost is
    /// then checked for one target, since each of the others adds colored mana, which no price
    /// for a target takes away.
    strives: bool,
    /// The spec being announced, and what is left of it. Those before it are passed over.
    from: Option<(SpecIx, Current)>,
    start: usize,
    found: Vec<Need>,
}

impl<'a, L: Layout> Needs<'a, L> {
    fn of(s: &'a State<L>, t: &'a GameTable, face: &Face, chooser: (Seat, Itself<L>, u64)) -> Self {
        Self {
            s,
            t,
            chooser,
            optional: !targets_only_raise(t),
            strives: t.can(Capability::SelfCostReduction) && strive::strives(face),
            from: None,
            start: 0,
            found: Vec::new(),
        }
    }

    /// Adds the targets of `specs`, those of one ability or mode with this `effect`.
    fn add(&mut self, specs: &'static [TargetSpec], effect: Option<&Effect>) -> Result<(), Full> {
        let start = self.start;
        self.start += specs.len();
        for (local, spec) in specs.iter().enumerate() {
            let [local, ix] = [local, start + local]
                .map(|n| SpecIx::new(u8::try_from(n).expect("target spec index fits u8")));
            let current = match self.from {
                Some((from, _)) if ix.index() < from.index() => continue,
                Some((from, current)) if ix == from => current,
                Some(_) | None => Current::Whole,
            };
            let (left, more) = match current {
                Current::Exactly(left) => (left, 0),
                Current::Whole => self.whole(spec, effect, local)?,
                Current::AfterOne => match self.whole(spec, effect, local)? {
                    (0, more) => (0, more.saturating_sub(1)),
                    (left, more) => (left - 1, more),
                },
            };
            if left > 0 || more > 0 {
                self.found.push(Need {
                    ix,
                    spec,
                    group_start: start,
                    left,
                    more,
                });
            }
        }
        Ok(())
    }

    /// How many targets `spec` needs, and how many it may have besides.
    fn whole(
        &self,
        spec: &TargetSpec,
        effect: Option<&Effect>,
        local: SpecIx,
    ) -> Result<(u8, u8), Full> {
        let (s, t) = (self.s, self.t);
        let (you, itself, x) = self.chooser;
        let mut left = u8::try_from(paid::required(s, t, spec, itself, x)).unwrap_or(u8::MAX);
        if left > 0 && spec.one_each() {
            left = super::restricted::fixed(s, spec, you, 0);
        }
        if !self.optional || !spec.optional || !paid::applies(s, t, spec, || itself) {
            return Ok((left, 0));
        }
        let mut most = spec.most(u8::try_from(x).unwrap_or(u8::MAX), 0);
        if self.strives {
            most = most.min(1);
        }
        if t.can(Capability::DividesDamage)
            && let (Some(effect), Some(spell)) = (effect, itself.spell)
            && let Some(shares) =
                divide::most_shares(s, t, effect, local, (spell, itself.costs()), you, x)?
        {
            most = most.min(shares);
        }
        Ok((left, most.saturating_sub(left)))
    }
}

/// The numbers of targets, from `least` to `most`, the spell on top of the stack may announce for
/// its `spec`th target: those for which some targets, with those it needs besides, leave
/// its cost payable. One number is checked for all of them together, as two creatures may each
/// cost life that its caster has only once. Where no target lowers the cost, the least is always
/// one of them.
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
    if targets_only_raise(t) {
        for n in (least + 1..=most).rev() {
            if completes_with(s, t, c, entry, Current::Exactly(n))? {
                return Ok((least..=n).collect());
            }
        }
        return Ok(vec![least]);
    }
    let mut counts = Vec::new();
    for n in least..=most {
        if completes_with(s, t, c, entry, Current::Exactly(n))? {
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

/// Whether the spell on top of the stack can have `count` targets for its `spec`th target, chosen
/// so that its cost is payable: where its kicks say how many targets it has, a number of kicks is
/// no answer unless that many can be paid for (see CR 601.2c, see CR 601.2f).
#[cold]
#[inline(never)]
pub(in crate::casting) fn payable_with<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
    entry: &StackEntry<L>,
    count: u8,
) -> Result<bool, Full> {
    completes_with(s, t, c, entry, Current::Exactly(count))
}

/// Whether the targets of the spell `entry` from its `spec`th on, with as many for that one as
/// `current` says, can be chosen so that its cost is payable.
#[allow(
    clippy::disallowed_methods,
    reason = "reads the cost of the face the spell is cast with"
)]
fn completes_with<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
    entry: &StackEntry<L>,
    current: Current,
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
    let more = if let Current::Exactly(n) = current {
        n
    } else {
        0
    };
    let check = RaiseCheck::of(s, t, c, entry, more)?;
    let needs = remaining_needs(s, t, c, entry, face, current)?;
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
