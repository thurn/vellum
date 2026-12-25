//! Choosing the cards an outlet exiles to collect evidence in the middle of a payment, as "{T},
//! Collect evidence 3: Add one mana of any color." does. Each card offered can still be followed by
//! others that reach the number, a color and the rest of the payment, which may need cards of the
//! same graveyard.
//!
//! Implements: none. Chooses what an outlet's cost takes during a payment (CR 605.3a).

use crate::bitboard::Bitboard;
use crate::decision::{OPTIONS, Opt};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Queue};
use crate::mana::{self, Outlet};
use crate::state::State;
use crate::table::GameTable;
use vellum_kernel::layout::PaymentCost;

use super::Keeps;
use super::picks::adds_enough;

/// The one way to pay of an outlet that collects evidence, and how much.
pub(super) fn collecting<L: Layout>(ways: &[Outlet<L>]) -> Option<(&Outlet<L>, u8)> {
    if let [o] = ways {
        Some((o, o.evidence()?))
    } else {
        None
    }
}

/// Whether outlet `o`, exiling the cards of `paid` and others above them until they reach evidence
/// `n`, can add mana with `cost` still payable after.
#[allow(clippy::too_many_arguments)]
pub(super) fn completes<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    o: &Outlet<L>,
    n: u8,
    paid: Bitboard<L::Slot>,
    cost: PaymentCost<L>,
    keeps: Keeps<'_, L>,
) -> Result<bool, Full> {
    for whole in mana::evidence_sets(s, t, player, n, o.fodder, paid) {
        if adds_enough(s, t, o, whole, cost, keeps)? {
            return Ok(true);
        }
    }
    Ok(false)
}

/// The answers of the next pick, those of `paid` picked: [`Opt::Done`] first, once they reach `n`,
/// each with `cost` still payable after.
#[allow(clippy::too_many_arguments)]
pub(super) fn options<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    o: &Outlet<L>,
    n: u8,
    paid: Bitboard<L::Slot>,
    cost: PaymentCost<L>,
    keeps: Keeps<'_, L>,
) -> Result<L::Queue<Opt<L>, OPTIONS>, Full> {
    let mut kept: L::Queue<Opt<L>, OPTIONS> = Default::default();
    for &option in mana::evidence_options(s, t, player, n, o.fodder, paid)?.iter() {
        let mut picked = paid;
        if let Opt::Object(slot) = option {
            picked.insert(slot);
        }
        if completes(s, t, player, o, n, picked, cost, keeps)? {
            kept.push(option)?;
        }
    }
    Ok(kept)
}

/// The answer taken without a question: the first under `greedy`, or the only one.
pub(super) fn forced<L: Layout>(options: &[Opt<L>], greedy: bool) -> Option<Opt<L>> {
    match options {
        [only] => Some(*only),
        [first, ..] if greedy => Some(*first),
        _ => None,
    }
}
