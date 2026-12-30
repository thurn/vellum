//! Tapping a source for its restricted mana toward one payment.
//!
//! Implements: none. The payment module declares the rules of mana abilities (CR 605.3).

use vellum_kernel::reference::Permanent;

use super::{Which, activate_as, tapped_source};
use crate::card::ManaColor;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::mana::remembered::{self, Paying};
use crate::replacement::event::Sink;
use crate::state::State;
use crate::table::GameTable;

/// [`activate`] for a source's restricted mana ability (`mana::rich`).
pub(in crate::mana) fn activate_restricted<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    permanent: Permanent<L>,
    color: ManaColor,
    paying: Paying<L>,
) -> Result<(), Full> {
    activate_as::<L, true>(
        s,
        t,
        sink,
        permanent,
        color,
        false,
        Which::Planned,
        Some(&paying),
    )
}

/// [`activate`] toward the payment `paying`, so that a source with a restricted mana ability
/// for each of two uses makes the mana this payment can spend.
pub(in crate::mana) fn activate_for<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    permanent: Permanent<L>,
    color: ManaColor,
    paying: Paying<L>,
) -> Result<(), Full> {
    activate_as::<L, false>(
        s,
        t,
        sink,
        permanent,
        color,
        false,
        Which::Planned,
        Some(&paying),
    )
}

/// Taps the source in `slot` for its restricted mana of the kind `color` and spends `n` of it
/// on what `paying` is for. Its mana is the last in the pool: the rest floats with its
/// restriction (see CR 106.6).
#[allow(clippy::too_many_arguments)]
pub(super) fn spend_restricted<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    player: Seat,
    slot: L::Slot,
    color: ManaColor,
    n: u64,
    paying: Paying<L>,
) -> Result<(), Full> {
    activate_restricted(s, t, sink, tapped_source(s, slot), color, paying)?;
    for _ in 0..n {
        let last = s.player(player).remembered_mana().len() - 1;
        remembered::spend(s, t, player, last, paying)?;
    }
    Ok(())
}
