//! Mana that can't be spent to pay generic mana costs ([`AlsoPays::EverythingButGeneric`]).
//!
//! Implements: none. [`super::remembered`] declares the rule of restricted mana, CR 106.6.
//!
//! Such mana pays colored and hybrid symbols alone, so spending as much of it as a cost has
//! symbols for never leaves less that other mana could pay: any other mana that would have paid
//! the symbol pays whatever is left, generic mana among it. A check of whether a cost can be paid
//! therefore takes the symbols this mana pays off the cost ([`covers`]) and asks whether the
//! player's other mana pays the rest ([`pays`]). Only which hybrid symbols it pays is a choice,
//! and each way is tried.
//!
//! [`Sources`] notes which of its mana is such mana ([`Sources::colored`]): none in a game with no
//! card that makes it, where nothing here runs.

use vellum_card::AlsoPays;
use vellum_card::mana::{HybridCounts as _, SymbolCount};
use vellum_kernel::mana_memory::RestrictionId;
use vellum_kernel::{Number as _, UnsignedNumber};

use super::remembered::Paying;
use super::rich::{RichSupply, Step, pays_from_units_with};
use super::solver::{Plan, Plans, RememberedSet};
use super::sources::Sources;
use super::{KINDS, Taps};
use crate::card::ManaCost;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Queue as _};
use crate::state::State;
use crate::table::GameTable;

/// An amount of mana of each kind.
pub(super) type Amounts = [u64; KINDS];

/// The mana among a payment's sources that can't pay generic mana.
#[derive(Clone, Debug)]
pub(super) struct Colored<L: Layout> {
    /// The entries of [`Sources::remembered`] that are such mana, a bit each.
    pub(super) entries: RememberedSet,
    /// The same sources without the activations that make such mana. A source left with none
    /// keeps its place, so that both lists count the same taps.
    others: Sources<L>,
}

/// Whether mana under the restriction the game numbered `id` can't pay generic mana.
pub(super) fn is_colored(t: &GameTable, id: RestrictionId) -> bool {
    t.restriction(id).also == AlsoPays::EverythingButGeneric
}

/// Whether `player` has floating mana that `paying` accepts and that can't pay generic mana, so that
/// no count of units says what they can pay.
pub(super) fn floats<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    paying: Paying<L>,
) -> bool {
    let held = s.player(player).remembered_mana();
    !held.is_empty()
        && (super::remembered::accepted_entries(s, t, player, paying).iter())
            .any(|&(at, ..)| is_colored(t, held[usize::from(at)].restriction))
}

impl<L: Layout> Sources<L> {
    /// Notes the mana among these sources that can't pay generic mana, if there is any.
    #[cold]
    #[inline(never)]
    pub(super) fn note_colored(&mut self, s: &State<L>, t: &GameTable, player: Seat) {
        if !(t.restrictions().iter()).any(|r| r.also == AlsoPays::EverythingButGeneric) {
            return;
        }
        let held = s.player(player).remembered_mana();
        let entries = (self.remembered().iter().enumerate())
            .filter(|&(_, &(at, ..))| is_colored(t, held[usize::from(at)].restriction))
            .fold(0, |bits, (i, _)| bits | 1 << i);
        let made = |sources: &Self| {
            (sources.extras.iter()).any(|e| e.activations.iter().any(|act| act.colored))
        };
        if entries == 0 && !made(self) {
            return;
        }
        let mut others = self.clone();
        for extra in &mut others.extras {
            extra.keep_activations(|act| !act.colored);
        }
        self.set_colored(Colored { entries, others });
    }

    /// The entries of the remembered mana that can't pay generic mana, a bit each.
    #[inline]
    pub(super) fn colored_entries(&self) -> RememberedSet {
        self.colored().map_or(0, |colored| colored.entries)
    }

    /// How much mana of each kind the entries in `of` are.
    fn amounts(&self, of: RememberedSet) -> Amounts {
        let mut amounts = [0; KINDS];
        for (i, &(_, kind, _)) in self.remembered().iter().enumerate() {
            if of & (1 << i) != 0 {
                amounts[usize::from(kind)] += 1;
            }
        }
        amounts
    }

    /// Whether a plan for `cost` that spends the remembered mana in `spent` spends none of it on
    /// generic mana it can't pay. The plan pays the whole cost with what it spends, so one whose
    /// colored mana all fits the cost's symbols pays the generic mana with the rest.
    #[inline]
    pub(super) fn keeps_generic(
        &self,
        spent: RememberedSet,
        cost: ManaCost<impl UnsignedNumber, impl SymbolCount>,
    ) -> bool {
        let spent = spent & self.colored_entries();
        spent == 0 || self.fits(spent, cost)
    }

    #[cold]
    #[inline(never)]
    fn fits(
        &self,
        spent: RememberedSet,
        cost: ManaCost<impl UnsignedNumber, impl SymbolCount>,
    ) -> bool {
        let mana = self.amounts(spent);
        covers(cost, mana, &mut |_, left| Ok(left == [0; KINDS])).unwrap_or(false)
    }

    /// [`Sources::pays`] where some of the remembered mana can't pay generic mana.
    #[cold]
    #[inline(never)]
    pub(super) fn pays_beside_colored(
        &self,
        pool: [L::Mana; KINDS],
        tapped: &Taps<L>,
        cost: ManaCost<impl UnsignedNumber, impl SymbolCount>,
    ) -> bool {
        let pays = |cost| {
            covers(
                cost,
                self.amounts(self.colored_entries()),
                &mut |rest, _| Ok(self.pays_without_colored(pool, tapped, rest)),
            )
        };
        if cost.has_other_ways() {
            super::monocolored::any(cost, &mut { pays })
        } else {
            pays(cost)
        }
        .unwrap_or(false)
    }
}

/// Keeps the plans that spend the most floating mana that can't pay generic mana. It pays only
/// symbols, and is gone as the step ends, so a plan that spends a land's mana in its place is never
/// better, and the player is not asked. Not where the mana spent does something to the spell or is
/// counted by it: then which mana it is matters.
#[cold]
#[inline(never)]
pub(super) fn keep_most_spent<L: Layout>(sources: &Sources<L>, plans: &mut Plans<L>) {
    let spent = |p: &Plan<L>| (p.remembered & sources.colored_entries()).count_ones();
    let most = plans.entries.iter().map(spent).max();
    plans.entries.retain(|p| Some(spent(p)) == most);
}

/// Calls `f` with each cost that `mana`, which pays no generic mana, can leave of `cost` by
/// paying as many of its symbols as it can, and the mana left over, until `f` says yes. Whether it
/// did. A monocolored hybrid symbol has to be written as one of its halves first
/// ([`super::monocolored::any`]).
pub(super) fn covers<N: UnsignedNumber, S: SymbolCount>(
    mut cost: ManaCost<N, S>,
    mut mana: Amounts,
    f: &mut dyn FnMut(ManaCost<N, S>, Amounts) -> Result<bool, Full>,
) -> Result<bool, Full> {
    // A symbol of one color first: such mana does it all the good it can, while a hybrid symbol
    // could be paid by the other color.
    for (symbols, mana) in cost.symbols.iter_mut().zip(&mut mana) {
        while *mana > 0 && *symbols != S::NO_SYMBOLS {
            *symbols -= S::from(1);
            *mana -= 1;
        }
    }
    if cost.hybrid.is_empty() {
        return f(cost, mana);
    }
    let pairs: Vec<(u8, u64)> = cost.hybrid.pairs().collect();
    cover_hybrids(cost, mana, &pairs, f)
}

/// [`covers`] for the hybrid symbols in `pairs`: every way, the most symbols paid first.
fn cover_hybrids<N: UnsignedNumber, S: SymbolCount>(
    cost: ManaCost<N, S>,
    mana: Amounts,
    pairs: &[(u8, u64)],
    f: &mut dyn FnMut(ManaCost<N, S>, Amounts) -> Result<bool, Full>,
) -> Result<bool, Full> {
    let Some((&(pair, count), rest)) = pairs.split_first() else {
        return f(cost, mana);
    };
    if count == 0 {
        return cover_hybrids(cost, mana, rest, f);
    }
    for kind in (0..KINDS).filter(|&k| pair & (1 << k) != 0 && mana[k] > 0) {
        let mut rest_cost = cost;
        rest_cost.hybrid = rest_cost.hybrid.without_one(pair);
        let mut left = mana;
        left[kind] -= 1;
        let mut pairs = pairs.to_vec();
        pairs[0].1 -= 1;
        if cover_hybrids(rest_cost, left, &pairs, f)? {
            return Ok(true);
        }
    }
    cover_hybrids(cost, mana, rest, f)
}

/// Whether a mana of `kind` that pays no generic mana can pay a symbol of `remaining`: one of its
/// color, a hybrid symbol with it, or a monocolored hybrid symbol of it.
pub(super) fn helps(
    remaining: ManaCost<impl UnsignedNumber, impl SymbolCount>,
    kind: usize,
) -> bool {
    Into::<u64>::into(remaining.symbols[kind]) != 0
        || remaining
            .hybrid
            .pairs()
            .any(|(pair, _)| pair & (1 << kind) != 0)
        || (kind < 5 && remaining.hybrid.monocolored().count(kind) > 0)
}

/// Whether the units of `base` and `spare` and the sources of `sources` not in `taps`, `rem_used`
/// and `extra_used` pay `cost`, as [`pays_from_units_with`] says, where some of the sources make
/// mana that can't pay generic mana.
///
/// Each member of a source that makes such mana is tapped for it, or left to its other
/// activations where it has any. A price or a toll of such an ability is not counted: its
/// controller can activate it before they pay.
#[cold]
#[inline(never)]
#[allow(clippy::too_many_arguments)]
pub(super) fn pays<L: Layout>(
    base: &RichSupply,
    colored: &Colored<L>,
    sources: &Sources<L>,
    taps: &Taps<L>,
    rem_used: RememberedSet,
    extra_used: &Taps<L>,
    cost: ManaCost<impl UnsignedNumber, impl SymbolCount>,
    spare: &RichSupply,
) -> Result<bool, Full> {
    let floating = sources.amounts(colored.entries & !rem_used);
    let rest_pays = &mut |base: &RichSupply, made: Amounts, used: &Taps<L>| {
        covers(cost, made, &mut |rest, _| {
            let (used, others) = (used, &colored.others);
            let rem_used = rem_used | colored.entries;
            pays_from_units_with(*base, others, taps, rem_used, used, rest, spare, None)
        })
    };
    tap(sources, 0, base, floating, extra_used.clone(), rest_pays)
}

/// Whether the rest of a cost is paid from some units, some mana that can't pay generic mana, and the
/// sources not used.
type RestPays<'a, L> = &'a mut dyn FnMut(&RichSupply, Amounts, &Taps<L>) -> Result<bool, Full>;

/// Calls `f` with each way of tapping the members of the sources from `at` onward for mana that
/// can't pay generic mana: the units of `base` with any other mana the activations make, that mana
/// with `made`, and the members used. Stops once `f` says yes, and returns whether it did.
fn tap<L: Layout>(
    sources: &Sources<L>,
    at: usize,
    base: &RichSupply,
    made: Amounts,
    used: Taps<L>,
    f: RestPays<'_, L>,
) -> Result<bool, Full> {
    let Some(extra) = sources.extras.get(at) else {
        return f(base, made, &used);
    };
    if used[at] < extra.count {
        for act in extra.activations.iter().filter(|act| act.is_free_colored()) {
            let found = act.each_made_split(&mut |other, colored| {
                let mut base = *base;
                let mut made = made;
                for (k, (&other, &colored)) in other.iter().zip(&colored).enumerate() {
                    if !other.is_zero() {
                        base.add(1 << k, other.to_i64());
                    }
                    made[k] = made[k].saturating_add(colored.to_u64());
                }
                let mut used = used.clone();
                used[at] += 1;
                // Going on says that no way was found.
                Ok(!tap(sources, at, &base, made, used, f)?)
            })?;
            if !found {
                return Ok(true);
            }
        }
    }
    // Those left make their other mana, if they have any.
    let mut used = used;
    if extra.activations.iter().all(|act| act.colored) {
        used[at] = extra.count;
    }
    tap(sources, at + 1, base, made, used, f)
}

/// What a sequence plan spends of the mana that can't pay generic mana: the cost that is left for
/// other mana, and how much of each kind that the plan's steps made it spends.
pub(super) type Covered = (ManaCost<u64, u64>, Amounts);

/// Each way that the mana of `steps` that can't pay generic mana, and all such mana among the
/// remembered mana `spent`, can pay symbols of `cost`, until `f` says yes. Whether it did.
#[cold]
#[inline(never)]
pub(super) fn each_covered<L: Layout>(
    sources: &Sources<L>,
    colored: &Colored<L>,
    spent: RememberedSet,
    steps: &[Step<L::Mana>],
    cost: ManaCost<u64, u64>,
    f: &mut dyn FnMut(Covered) -> Result<bool, Full>,
) -> Result<bool, Full> {
    let made = made_colored(sources, steps);
    let floating = sources.amounts(spent & colored.entries);
    let all = std::array::from_fn(|k| made[k].saturating_add(floating[k]));
    covers(cost, all, &mut |rest, left| {
        // The plan spends all the floating mana it names, so what is left over is the steps'.
        if (0..KINDS).any(|k| left[k] > made[k]) {
            return Ok(false);
        }
        f((rest, std::array::from_fn(|k| made[k] - left[k])))
    })
}

/// How much mana that can't pay generic mana `steps` make, by kind.
pub(super) fn made_colored<L: Layout>(sources: &Sources<L>, steps: &[Step<L::Mana>]) -> Amounts {
    let mut made: Amounts = [0; KINDS];
    let colored = |step: &&Step<L::Mana>| {
        sources.extras[usize::from(step.extra)].activations[step.activation].colored
    };
    for step in steps.iter().filter(colored) {
        for (made, n) in made.iter_mut().zip(&step.restricted_made) {
            *made = made.saturating_add(n.to_u64());
        }
    }
    made
}
