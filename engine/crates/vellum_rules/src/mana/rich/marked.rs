//! The mana of a rich activation, and of a plan's sequence, that a spell counts by what made it
//! ([`super::super::remembered`]'s marks).
//!
//! Implements: none. Counts marked mana for the mana planner.

use vellum_kernel::UnsignedNumber;

use super::super::KINDS;
use super::super::solver::PlanRef;
use super::super::sources::Sources;
use super::{Extra, RichActivation, Sequence};
use crate::layout::Layout;

impl<M: UnsignedNumber> RichActivation<M> {
    /// How much of the unrestricted mana that one activation makes comes from other effects, which
    /// add it as its source is tapped.
    #[cold]
    pub(super) fn added(&self) -> u64 {
        (self.extra_terms().iter()).fold(self.type_produced.to_u64(), |n, term| {
            n.saturating_add(term.amount.to_u64())
        })
    }

    /// What of `made`, the unrestricted mana one activation made, its own ability made and not
    /// an effect that adds mana as its source is tapped: all of it but the kinds and amounts of
    /// those additions.
    #[cold]
    pub(super) fn own_made(&self, mut made: [M; KINDS]) -> [M; KINDS] {
        if self.restricted {
            return [M::ZERO; KINDS];
        }
        let own = self.own_terms();
        let mut left = own
            .iter()
            .fold(0, |n: u64, t| n.saturating_add(t.amount.to_u64()));
        for term in self
            .extra_terms()
            .iter()
            .filter(|t| t.kinds.is_power_of_two())
        {
            let n = &mut made[term.kinds.trailing_zeros() as usize];
            *n = n.checked_sub(term.amount).unwrap_or(M::ZERO);
        }
        for (k, n) in made.iter_mut().enumerate() {
            let makes = own.iter().any(|t| t.kinds & (1 << k) != 0);
            let mine = if makes { n.to_u64().min(left) } else { 0 };
            left -= mine;
            *n = M::try_from_u64(mine).expect("no more than was made");
        }
        made
    }

    /// The kind of `made` that the ability of a basic land type made, which `made` counts with what
    /// other effects added: its own kind, or the one that was chosen where an effect lets the player
    /// choose the color ([`vellum_card::ManaChange::ReplaceWithChosen`]).
    pub(super) fn intrinsic_kind(&self, made: [M; KINDS]) -> usize {
        let term = self.terms()[0];
        let own = |k: &usize| {
            let added = (self.extra_terms().iter())
                .filter(|t| t.kinds == 1 << k)
                .fold(0, |n: u64, t| n.saturating_add(t.amount.to_u64()));
            term.kinds & (1 << k) != 0
                && made[*k].to_u64() >= added.saturating_add(term.amount.to_u64())
        };
        let lowest = term.kinds.trailing_zeros() as usize;
        if term.kinds.is_power_of_two() {
            lowest
        } else {
            (0..KINDS).find(own).unwrap_or(lowest)
        }
    }
}

/// How much of the mana of each kind that `plan` of `sources` spends on the cost by its sequence
/// `seq` a watched source made. `pool` is how much of the floating mana is marked, and `classes` and
/// `extras` which of the sources are watched. The steps are read in order, each price taking the
/// unmarked mana of a kind that is there by then first, as paying it does.
#[cold]
#[inline(never)]
pub(in crate::mana) fn spent<L: Layout>(
    sources: &Sources<L>,
    plan: PlanRef<'_, L>,
    seq: &Sequence<L::Mana>,
    pool: [u64; KINDS],
    classes: &[bool],
    extras: &[bool],
) -> [u64; KINDS] {
    let mut marked = pool;
    let mut restricted = [0u64; KINDS];
    // The floating mana, marked or not: what the plan spends and leaves that nothing makes.
    let mut all: [u64; KINDS] = std::array::from_fn(|k| {
        let prices = seq.steps.iter().map(|step| u64::from(step.price_spend[k]));
        let used = plan.left[k]
            .to_u64()
            .saturating_add(seq.final_spend[k].to_u64());
        let made = seq.steps.iter().map(|step| step.made[k].to_u64());
        (prices.fold(used, u64::saturating_add)).saturating_sub(made.fold(0, u64::saturating_add))
    });
    for &(class, color) in &seq.plain {
        let at = usize::from(class);
        let c = &sources.classes()[at];
        let n = if classes[at] { u64::from(c.amount) } else { 0 };
        if c.is_restricted() {
            restricted[usize::from(color)] += n;
        } else {
            // `all` has it already, as mana that no step makes.
            marked[usize::from(color)] += n;
        }
    }
    // What effects add for this payment alone is no mana of the tapped source. Which of the restricted
    // mana is spent is not said, so that is counted as spent first.
    let mut added = [0u32; KINDS];
    for step in &seq.steps {
        let act = &sources.extras[usize::from(step.extra)].activations[step.activation];
        for (added, &n) in added.iter_mut().zip(&act.reserved) {
            *added = added.saturating_add(n.into());
        }
    }
    for step in &seq.steps {
        let watched = extras[usize::from(step.extra)];
        let act = &sources.extras[usize::from(step.extra)].activations[step.activation];
        let own = act.own_made(step.made);
        for k in 0..KINDS {
            all[k] = all[k].saturating_sub(step.price_spend[k].into());
            marked[k] = marked[k].min(all[k]);
            all[k] = all[k].saturating_add(step.made[k].to_u64());
            if watched {
                marked[k] = marked[k].saturating_add(own[k].to_u64());
            }
        }
        if watched {
            let spent = if act.colored {
                seq.colored_spend
            } else {
                seq.restricted_spend
            };
            let made = act.own_restricted(step.restricted_made);
            for (k, sum) in restricted.iter_mut().enumerate() {
                let spent = spent[k].saturating_sub(added[k]);
                *sum += made[k].to_u64().min(spent.into());
            }
        }
    }
    std::array::from_fn(|k| {
        restricted[k].saturating_add(marked[k].min(seq.final_spend[k].to_u64()))
    })
}

/// How much mana of each kind a plan of `sources` with the sequence `seq` spends on the cost, but
/// for the mana that remembers.
#[cold]
pub(in crate::mana) fn all_spent<L: Layout>(
    sources: &Sources<L>,
    seq: &Sequence<L::Mana>,
) -> [u64; KINDS] {
    let mut spent: [u64; KINDS] = std::array::from_fn(|k| {
        (seq.final_spend[k].to_u64()).saturating_add(seq.restricted_spend[k].into())
    });
    for &(class, color) in &seq.plain {
        let c = &sources.classes()[usize::from(class)];
        if c.is_restricted() {
            spent[usize::from(color)] += u64::from(c.amount);
        }
    }
    spent
}

/// Which of the extras of `extras` hold only sources that `watched` accepts.
pub(in crate::mana) fn watched_extras<L: Layout>(
    extras: &[Extra<L>],
    watched: crate::bitboard::Bitboard<L::Slot>,
) -> Vec<bool> {
    (extras.iter())
        .map(|extra| !extra.is_paid_life() && extra.members & watched == extra.members)
        .collect()
}
