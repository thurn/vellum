//! The power and toughness that a permanent takes from what its own replacement sacrificed as it
//! enters ([`vellum_card::EntryAction::SacrificeForSize`]).
//!
//! Implements: none. The parent module declares the choice (see CR 614.12a).

use vellum_kernel::Number as _;
use vellum_kernel::event::EnteringCopy;
use vellum_kernel::store::Duration;

use super::sacrifice;
use crate::bitboard::Bitboard;
use crate::fixed::Full;
use crate::layout::{Layout, Queue as _};
use crate::replacement::event::Sink;
use crate::replacement::{Move, entering_values, selected_copy};
use crate::state::State;
use crate::table::GameTable;

/// Sacrifices `picked` for the permanent that `m` moves, whose power becomes their total power and
/// whose toughness becomes their total toughness, each read as it last is on the battlefield (see
/// CR 608.2h). The numbers join its copiable values, those of what it enters as a copy of if it does
/// (see [CR 707.2]): "The copiable values are the values derived from the text printed on the object ...
/// as modified by other copy effects, by its face-down status, and by “as . . . enters” and “as . . .
/// is turned face up” abilities that set power and toughness". So a copy of the permanent has them,
/// and it keeps them if it loses its abilities. Out of line: only such a permanent comes here.
///
/// [CR 707.2]: https://yawgatog.com/resources/magic-rules/#R7072
#[cold]
#[inline(never)]
pub(super) fn sacrificed<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    m: Move<L>,
    picked: Bitboard<L::Slot>,
) -> Result<Move<L>, Full> {
    let (power, toughness) = picked.fold((0i64, 0i64), |(power, toughness), slot| {
        (
            power.saturating_add(s.power(t, slot).to_i64()),
            toughness.saturating_add(s.toughness(t, slot).to_i64()),
        )
    });
    if !picked.is_empty() {
        sacrifice(s, t, sink, m.slot, picked)?;
    }
    let values = entering_values(s, t, m.slot, m.entry, selected_copy(sink, m.slot));
    // Nothing to set: it is that size already.
    let now = (i64::from(values.power(t)), i64::from(values.toughness(t)));
    if now == (power, toughness) {
        return Ok(m);
    }
    let sized = values.recorded(t).with_defined_pt(t, power, toughness)?;
    let copies = sink.copies.as_mut_slice();
    if let Some(copy) = copies.iter_mut().find(|copy| copy.copier == m.slot) {
        copy.values = sized;
    } else {
        sink.copies.push(EnteringCopy {
            copier: m.slot,
            original_face: m.entry.face,
            values: sized,
            duration: Duration::Indefinite,
        })?;
    }
    Ok(m)
}
