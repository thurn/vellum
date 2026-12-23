//! The layer results while a payment changes how much unspent mana a player has.
//!
//! Implements: none. Refreshes the layers for abilities that count unspent mana.

use crate::continuous::layers;
use crate::fixed::Full;
use crate::layout::Layout;
use crate::replacement::event::Sink;
use crate::state::State;
use crate::table::{Capability, GameTable};

/// Brings the layer results up to date after mana was added or spent, in a game whose cards ask
/// how much unspent mana a player has ([`vellum_card::Amount::UnspentMana`]): "as long as you
/// have six or more unspent mana". A payment changes the pool between the sources it taps, and
/// reads each source's characteristics.
#[inline]
pub(super) fn settle_unspent<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
) -> Result<(), Full> {
    if t.can(Capability::ReadsUnspentMana) {
        layers::refresh(s, t, sink)?;
    }
    Ok(())
}
