//! The options a step of a payment has beside its plans: each mana ability that may have to go
//! first and each outlet.
//!
//! Implements: none. The module above declares the rules of paying with mana.

use vellum_kernel::layout::PaymentCost;

use super::picks::takes_any;
use super::{Keeps, activation, by_ability, sacrificed, simulate};
use crate::bitboard::Bitboard;
use crate::card::ManaCost;
use crate::decision::{OPTIONS, Opt};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Queue as _};
use crate::mana::{self, Paying};
use crate::state::State;
use crate::table::GameTable;

/// Whether a payment of `cost` by `player`, whose plans pay none of it, can still be made by
/// first adding mana a permanent an outlet could sacrifice makes, or by activating an outlet,
/// as `keeps` judges what follows.
pub(in crate::casting) fn payable_through<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    cost: PaymentCost<L>,
    exclude: Bitboard<L::Slot>,
    paying: Paying<L>,
    keeps: Keeps<'_, L>,
) -> Result<bool, Full> {
    let mut out: L::Queue<Opt<L>, OPTIONS> = Default::default();
    let found = Found::First(&mut out);
    step_options(s, t, player, cost, exclude, paying, keeps, found)?;
    Ok(!out.is_empty())
}

/// Where [`step_options`] puts the options it finds: every one of them, or only the first,
/// for a caller that asks whether there is any.
pub(super) enum Found<'a, L: Layout> {
    All(&'a mut L::Queue<Opt<L>, OPTIONS>),
    First(&'a mut L::Queue<Opt<L>, OPTIONS>),
}

impl<L: Layout> Found<'_, L> {
    /// Adds `option`; returns whether the caller has all it asked for.
    pub(super) fn push(&mut self, option: Opt<L>) -> Result<bool, Full> {
        match self {
            Found::All(out) => out.push(option).map(|()| false),
            Found::First(out) => out.push(option).map(|()| true),
        }
    }
}

/// Adds to `out` the options of a payment by plan of `cost` beside its plans: each mana
/// ability that may have to go first ([`mana::floats_first`]), then each outlet, each only if
/// `keeps` says the cost is still payable after it. None of them taps or sacrifices `exclude`.
/// Each `keeps` may search further outlet activations, so a caller that asks only whether
/// there is an option ([`Found::First`]) stops at the first.
#[allow(clippy::too_many_arguments)]
pub(super) fn step_options<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    cost: PaymentCost<L>,
    exclude: Bitboard<L::Slot>,
    paying: Paying<L>,
    keeps: Keeps<'_, L>,
    mut out: Found<'_, L>,
) -> Result<(), Full> {
    let outlets = mana::outlets_for(s, t, player, exclude, paying);
    let fodder = sacrificed(&outlets);
    if !fodder.is_empty() {
        for &option in mana::manual_candidates(s, t, player, ManaCost::NONE, paying, fodder)?.iter()
        {
            let Some(slot) = option.slot() else {
                continue;
            };
            if !mana::floats_first(s, t, slot, fodder) {
                continue;
            }
            for option in mana::each_kind(s, t, option, &paying)? {
                let after = simulate(s, t, |after, sink| {
                    mana::manual_pay(after, t, sink, player, ManaCost::NONE, option, paying)?;
                    Ok(())
                })?;
                if keeps(&after, cost)? && out.push(option.into())? {
                    return Ok(());
                }
            }
        }
    }
    for ways in by_ability(&outlets) {
        if takes_any(s, t, ways, cost, keeps)? && out.push(activation(ways))? {
            return Ok(());
        }
    }
    Ok(())
}
