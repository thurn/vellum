//! The steps of a payment with the mana of lands alone, every mana of which they produce is spent
//! on it ([`mana::Paying::spends_all_made`]): an outlet that is a land, as Phyrexian Tower is, and
//! a mana ability activated by hand. Each step spends what it made before the next, so that none
//! of it is left over.
//!
//! Implements: none. The module above declares the rules of paying with mana.

use vellum_kernel::UnsignedNumber as _;
use vellum_kernel::layout::PaymentCost;

use super::{payable_through, simulate};
use crate::bitboard::Bitboard;
use crate::card::ManaColor;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Number as _};
use crate::mana::{self, KINDS, ManualOption, Paying};
use crate::replacement::event::Sink;
use crate::state::State;
use crate::table::GameTable;

/// What the payer had before a step: the mana in their pool, and what other effects add to each
/// permanent they could tap.
pub(in crate::casting) struct Before<L: Layout> {
    player: Seat,
    paying: Paying<L>,
    pool: [L::Mana; KINDS],
    added: Vec<(L::Slot, [u64; KINDS])>,
}

/// What a step leaves to pay, and the mana it spent by kind.
pub(in crate::casting) type Spent<L> = (PaymentCost<L>, [<L as Layout>::Mana; KINDS]);

impl<L: Layout> Before<L> {
    /// `None` for a payment that may leave mana unspent.
    pub(in crate::casting) fn of(
        s: &State<L>,
        t: &GameTable,
        player: Seat,
        paying: Paying<L>,
    ) -> Result<Option<Self>, Full> {
        if !paying.spends_all_made() {
            return Ok(None);
        }
        Ok(Some(Self {
            player,
            paying,
            pool: s.player(player).mana().amounts(),
            added: mana::added_by_others(s, t, player, paying)?,
        }))
    }

    /// Spends on `cost` the mana that the step added to the pool in `s`. `None` where some that a
    /// land produced can't be spent on it.
    pub(in crate::casting) fn spend_made(
        &self,
        s: &mut State<L>,
        t: &GameTable,
        sink: &mut Sink<L>,
        mut cost: PaymentCost<L>,
    ) -> Result<Option<Spent<L>>, Full> {
        let mut spent = [L::Mana::ZERO; KINDS];
        // What other effects added to the permanents the step tapped or took.
        let mut others = [0; KINDS];
        for &(slot, added) in &self.added {
            let object = s.object(slot);
            if !object.on_battlefield() || object.is_tapped() {
                for (total, n) in others.iter_mut().zip(added) {
                    *total += n;
                }
            }
        }
        for (k, color) in ManaColor::ALL.into_iter().enumerate() {
            while s.player(self.player).mana().amounts()[k] > self.pool[k] {
                let option = ManualOption::Pool(color);
                let (left, paid) =
                    mana::manual_pay(s, t, sink, self.player, cost, option, self.paying)?;
                if paid.is_none() {
                    break;
                }
                cost = left;
                spent[k] = spent[k].checked_add(L::Mana::ONE).ok_or(Full::here())?;
            }
            let have = s.player(self.player).mana().amounts()[k];
            if have.to_u64() > self.pool[k].to_u64() + others[k] {
                return Ok(None);
            }
        }
        Ok(Some((cost, spent)))
    }
}

/// Whether `player` can pay `cost`, which no plan pays, by activating an outlet or a mana
/// ability first.
#[cold]
#[inline(never)]
pub(crate) fn payable_by_steps<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    cost: PaymentCost<L>,
    exclude: Bitboard<L::Slot>,
    paying: Paying<L>,
) -> Result<bool, Full> {
    let Some(before) = Before::of(s, t, player, paying)? else {
        return Ok(false);
    };
    let keeps = |after: &State<L>, cost: PaymentCost<L>| {
        let mut rest = None;
        let after = simulate(after, t, |after, sink| {
            rest = before.spend_made(after, t, sink, cost)?;
            Ok(())
        })?;
        match rest {
            Some((rest, _)) => mana::payable(&after, t, player, rest, exclude, paying),
            None => Ok(false),
        }
    };
    payable_through(s, t, player, cost, exclude, paying, &keeps)
}
