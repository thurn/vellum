//! What a permanent enters with because of the way its spell was cast.
//!
//! Implements: none. The replacement module declares entering with counters (CR 614.1c).

use crate::card::{CastingOption, Face};
use crate::fixed::Full;
use crate::layout::Layout;
use crate::replacement::event::Entry;
use crate::state::{CounterKind, StackEntry};

/// Gives `how` the counters the permanent enters with for the options `entry`, a spell with
/// `face`, was cast with: impending's time counters (see CR 702.176a), and the counter of a
/// permission to cast the card from a graveyard, "If you do, it enters with a finality counter on
/// it." ([`CastingOption::FromGraveyard`]).
pub(super) fn counters<L: Layout>(
    entry: &StackEntry<L>,
    face: &Face,
    how: &mut Entry<L>,
) -> Result<(), Full> {
    for option in entry.costs().listed(face) {
        if let CastingOption::Impending { counters, .. } = option {
            how.enters_with(CounterKind::Time, counters.into())?;
        } else if let CastingOption::FromGraveyard {
            enters_with: Some(kind),
            ..
        } = option
        {
            how.enters_with(kind, 1u8.into())?;
        }
    }
    Ok(())
}
