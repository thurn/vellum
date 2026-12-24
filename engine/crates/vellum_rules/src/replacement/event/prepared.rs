//! Permanents that enter prepared.
//!
//! Implements: none. Carries out CR 723.3c for the permanents of one event.

use super::{Preparation, PreparedMove, Sink};
use crate::fixed::Full;
use crate::layout::Layout;
use crate::state::{State, Zone};
use crate::table::GameTable;

/// Creates the prepare spell copies for permanents that entered prepared before any enters
/// trigger reads the completed batch (see CR 723.3c).
#[cold]
#[inline(never)]
pub(super) fn prepare_arrivals<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    moves: &[PreparedMove<L>],
) -> Result<(), Full> {
    for &(slot, _, dest, entry, _) in moves {
        if dest == Zone::Battlefield
            && entry.preparation == Preparation::Prepared
            && let Some(permanent) = s.permanent_at(slot)
        {
            crate::objects::preparation::prepare(s, t, sink, permanent)?;
        }
    }
    Ok(())
}
