//! Outlets that take several objects at once, as "Tap two untapped creatures you control: Add
//! one mana of any color" and forage's "Exile three cards from your graveyard" do, in the search
//! over outlets. Each activation takes them together (see
//! [CR 118.3]): "A player can't pay a cost without having the necessary resources to pay it
//! fully."
//!
//! Implements: none. Counts the mana of outlets that take several objects.
//!
//! [CR 118.3]: https://yawgatog.com/resources/magic-rules/#R1183

use std::collections::BTreeSet;

use vellum_card::mana::SymbolCount;
use vellum_kernel::UnsignedNumber;
use vellum_kernel::stacks::TokenMultiplicity as _;

use crate::bitboard::Bitboard;
use crate::card::{CostAction, ManaCost};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::replacement::event::Sink;
use crate::state::State;
use crate::table::GameTable;

use super::super::super::outlet::evidence_sets;
use super::super::super::remembered::Paying;
use super::{Position, RichSupply, Search, Substitutes, outlets_for, pays_unstacked};

/// The most tokens [`pays_through_outlets`] takes off one stack, so that a cost of hundreds
/// does not fill the board of the copy it searches.
pub(super) const MOST_PEELED: u64 = 16;

/// Whether `player` can pay `cost` with none of `exclude` for what `paying` is for, activating
/// outlets in some order as well as their other mana abilities. `false` at once where they
/// control no outlet that could take a permanent.
///
/// The search takes each permanent once, and a stack of identical tokens is one permanent to
/// it. So where an outlet could take a stack, the search runs on a copy of the game with as
/// many tokens taken off the stack as the cost could use, each a permanent of its own.
#[cold]
#[inline(never)]
pub(in crate::mana) fn pays_through_outlets<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    cost: ManaCost<impl UnsignedNumber, impl SymbolCount>,
    exclude: Bitboard<L::Slot>,
    paying: Paying<L>,
) -> Result<bool, Full> {
    pays_with_outlets(s, t, player, cost, exclude, paying, None)
}

/// Where permanents that make no mana of their own may pay in place of mana, those an
/// outlet takes cannot pay a second time (see CR 118.3).
#[cold]
#[inline(never)]
#[allow(clippy::too_many_arguments)]
pub(in crate::mana) fn pays_with_outlets<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    cost: ManaCost<impl UnsignedNumber, impl SymbolCount>,
    exclude: Bitboard<L::Slot>,
    paying: Paying<L>,
    mut substitutes: Option<Substitutes<'_, L>>,
) -> Result<bool, Full> {
    if cost.has_other_ways() {
        return crate::mana::monocolored::any(cost, &mut |cost| {
            pays_with_outlets(s, t, player, cost, exclude, paying, substitutes)
        });
    }
    if !L::Multiplicity::SUPPORTED || !s.has_stacks() {
        return pays_unstacked(s, t, player, cost, exclude, paying, substitutes);
    }
    let mut peeled = None;
    for o in outlets_for(s, t, player, exclude, paying) {
        // Each activation adds at least one mana.
        let most = (cost.total(0).to_u64())
            .saturating_mul(o.takes.into())
            .min(MOST_PEELED);
        // Each token of a stack of outlets that take nothing is activated for one mana or more.
        let (itself, most) = if o.takes == 0 {
            (
                Bitboard::single(o.slot),
                cost.total(0).to_u64().min(MOST_PEELED),
            )
        } else {
            (Bitboard::EMPTY, most)
        };
        for slot in (o.fodder | itself).one_per_stack().sorted(|slot| slot) {
            let after = peeled.get_or_insert_with(|| s.clone());
            let held = after.multiplicity(slot);
            // A second outlet that takes the same stack finds what the first left of it.
            for _ in 1..held.min(most) {
                let split = after.split_token_stack(&mut Sink::off(), slot, 1)?;
                if let Some(substitutes) = &mut substitutes
                    && substitutes.objects.contains(slot)
                {
                    substitutes.objects.insert(split);
                }
            }
        }
    }
    let s = peeled.as_ref().unwrap_or(s);
    pays_unstacked(s, t, player, cost, exclude, paying, substitutes)
}

/// `pool` with what an outlet adds.
fn merge_supply(pool: &RichSupply, delta: &RichSupply) -> RichSupply {
    let mut p = *pool;
    for (kinds, n) in delta.nonempty() {
        p.add(kinds, n);
    }
    p
}

impl<L: Layout> Search<'_, L> {
    /// `pool` and `restricted` after the outlet at `i` adds `delta`: to the mana that pays only the
    /// cost where the outlet's mana is restricted.
    pub(super) fn adding(
        &self,
        i: usize,
        pool: &RichSupply,
        restricted: &RichSupply,
        delta: &RichSupply,
    ) -> (RichSupply, RichSupply) {
        if self.outlets[i].printed.spend().is_some() {
            (*pool, merge_supply(restricted, delta))
        } else {
            (merge_supply(pool, delta), *restricted)
        }
    }

    /// Whether the cost is paid after the outlet at `i`, whose cost taps several permanents or
    /// exiles several cards, or cards that collect evidence, or takes no object, takes some of those it can and what follows. What is left of a stack of tokens
    /// ([`pays_through_outlets`]) counts for as many as it holds, and is used no further once
    /// one of them is tapped.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn take_several(
        &self,
        i: usize,
        gone: Bitboard<L::Slot>,
        tapped: Bitboard<L::Slot>,
        pool: &RichSupply,
        restricted: &RichSupply,
        seen: &mut BTreeSet<Position<L>>,
    ) -> Result<bool, Full> {
        let o = &self.outlets[i];
        let able = o.fodder & !gone & !tapped;
        let sets = match o.evidence() {
            Some(n) => evidence_sets(self.s, self.t, self.player, n, able, Bitboard::EMPTY),
            None => self.sets(able, o.takes.into()),
        };
        for taken in sets {
            let (mut next, mut next_gone) = (tapped, gone);
            if o.action == CostAction::Tap {
                next |= taken;
            } else {
                next_gone |= taken;
            }
            if o.taps_self {
                next.insert(o.slot);
            }
            if o.sacrifices_self {
                next_gone.insert(o.slot);
            }
            let outcomes = self.products[i].outcomes_most(self.s, self.t, o, next_gone)?;
            for delta in outcomes.iter() {
                let (p, r) = self.adding(i, pool, restricted, delta);
                if self.dfs(next_gone, next, &p, &r, seen)? {
                    return Ok(true);
                }
            }
        }
        Ok(false)
    }

    /// The sets of `able` that hold `n` permanents, each once: of permanents that lead to the
    /// same payment, the lowest go first ([`Search::takes`]).
    fn sets(&self, able: Bitboard<L::Slot>, n: u64) -> Vec<Bitboard<L::Slot>> {
        let mut found = BTreeSet::new();
        let mut open = vec![(Bitboard::EMPTY, n)];
        while let Some((taken, left)) = open.pop() {
            if left == 0 {
                found.insert(taken.one_per_stack().sorted(|slot| slot));
                continue;
            }
            for slot in self
                .takes(able & !taken)
                .one_per_stack()
                .sorted(|slot| slot)
            {
                let mut next = taken;
                next.insert(slot);
                let held = self.s.each_token(Bitboard::single(slot)).count();
                open.push((next, left.saturating_sub(held)));
            }
        }
        found
            .into_iter()
            .map(|slots| slots.into_iter().collect())
            .collect()
    }
}
