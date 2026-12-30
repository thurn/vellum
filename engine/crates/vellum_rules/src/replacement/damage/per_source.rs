//! "If a creature would deal combat damage to you and/or one or more creatures you control, prevent
//! X of that damage" ([`Rewrite::PreventCountedPerSource`]): X of all the damage that one source
//! deals at one time, whatever it is dealt to.
//!
//! Implements: none. Counts for a prevention effect that its parent module applies.

use vellum_kernel::UnsignedNumber as _;

use super::{Change, Damage, Key, Prevented, modifiers, remaining};
use crate::card::{Ability, AbilityKind, ObjectAbility, Replaced, Rewrite};
use crate::fixed::Full;
use crate::layout::{Layout, Queue as _};
use crate::replacement::event::ReplacementKind;
use crate::state::{ObjectRef, State};
use crate::table::GameTable;

/// What one ability prevented of the damage that one source deals at one time.
struct Row<L: Layout> {
    ability: (L::Slot, ObjectAbility),
    source: ObjectRef<L>,
    /// Of the damage of each token, where the source is a stack of them.
    prevented: u64,
}

/// What each ability prevented so far of the damage that each source deals at one time.
pub(super) struct Tally<L: Layout>(Vec<Row<L>>);

impl<L: Layout> Tally<L> {
    pub(super) const NONE: Tally<L> = Tally(Vec::new());

    /// How much of the damage of `source` the `ability` still prevents, which prevents `most` of it
    /// in all.
    pub(super) fn left(
        &self,
        ability: (L::Slot, ObjectAbility),
        source: ObjectRef<L>,
        most: u32,
    ) -> u32 {
        let row = (self.0.iter()).find(|row| row.ability == ability && row.source == source);
        let prevented = row.map_or(0, |row| row.prevented);
        most.saturating_sub(u32::try_from(prevented).unwrap_or(u32::MAX))
    }

    fn add(&mut self, ability: (L::Slot, ObjectAbility), source: ObjectRef<L>, prevented: u64) {
        let row = (self.0.iter_mut()).find(|row| row.ability == ability && row.source == source);
        if let Some(row) = row {
            row.prevented += prevented;
        } else {
            self.0.push(Row {
                ability,
                source,
                prevented,
            });
        }
    }
}

/// What the ability `by` does to the damage `p`, which adds to it or prevents of it the `amount` that
/// `rewrite` counts now. None where it does nothing.
pub(super) fn counted<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    (p, counters): (&Damage<L>, &Prevented<L>),
    by: (L::Slot, ObjectAbility),
    (rewrite, amount): (Rewrite, vellum_card::Amount),
) -> Result<Option<Change>, Full> {
    let n = crate::interpret::amount_for(s, t, by.0, s.controller(by.0), amount)?;
    let (n, change): (u32, fn(u32) -> Change) = if matches!(rewrite, Rewrite::PreventCounted(_)) {
        (n, Change::PreventEach)
    } else if matches!(rewrite, Rewrite::MayPreventCounted(_)) {
        (n, Change::MayPreventEach)
    } else if matches!(rewrite, Rewrite::PreventCountedPerSource(_)) {
        let left = counters.per_source.left(by, p.source, n);
        (left, Change::PreventOfSource)
    } else {
        (n, Change::Plus)
    };
    Ok((n > 0).then(|| change(n)))
}

/// What is left of the damage `p` once the ability `key` prevented up to `n` of what its source, or
/// each token of a stack that is its source, deals of it. `counters` remembers how much that was,
/// for the rest of the damage that the source deals at the same time.
pub(super) fn prevent<L: Layout>(
    counters: &mut Prevented<L>,
    key: Key<L::Slot>,
    p: &Damage<L>,
    n: u32,
) -> Result<L::Count, Full> {
    let sources = counters.sources();
    let rest = remaining::less_each::<L>(p.amount, n, sources)?;
    if let Key::Ability(slot, ability) = key {
        let prevented = p.amount.to_u64().saturating_sub(rest.to_u64());
        let each = prevented.div_ceil(sources.max(1));
        counters.per_source.add((slot, ability), p.source, each);
    }
    Ok(rest)
}

/// Whether some permanent now has such an ability, so that a combat with another replacement of damage
/// looks at none of its damage for one.
pub(crate) fn prevents<L: Layout>(s: &State<L>, t: &GameTable) -> bool {
    super::super::replacements(s, t, ReplacementKind::Damage, |_, _, r| {
        matches!(r.rewrite, Rewrite::PreventCountedPerSource(_)).then_some(())
    })
    .next()
    .is_some()
}

/// How much of the combat damage that `p` is part of the abilities of permanents would prevent for
/// its source as a whole, and the first permanent with such an ability. None where no such ability
/// applies to it, or where another effect prevents all of `p` and leaves the ability nothing to do.
pub(crate) fn most_prevented<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    p: &Damage<L>,
) -> Result<Option<(L::Slot, u64)>, Full> {
    let mut most = None;
    let amount = |_, a: &Ability, r: &crate::card::Replacement| match (r.replaces, r.rewrite) {
        (Replaced::Damage(matching), Rewrite::PreventCountedPerSource(amount))
            if a.kind() == AbilityKind::Replacement =>
        {
            Some((matching, amount))
        }
        _ => None,
    };
    for (slot, _, _, (matching, amount)) in
        super::super::replacements(s, t, ReplacementKind::Damage, amount)
    {
        if !modifiers::accepts(s, t, matching, slot, p) {
            continue;
        }
        let n = crate::interpret::amount_for(s, t, slot, s.controller(slot), *amount)?;
        let (_, sum) = most.get_or_insert((slot, 0_u64));
        *sum += u64::from(n);
    }
    if most.is_some() && (!p.preventable.of(s, t, p.to) || modifiers::unpreventable(s, t, p)) {
        return Ok(None);
    }
    if most.is_some() {
        let found = super::candidates(s, t, p, &Prevented::new(s), &[])?;
        if (found.iter().flatten()).any(|c| c.change == Change::PreventAll) {
            return Ok(None);
        }
    }
    Ok(most)
}
