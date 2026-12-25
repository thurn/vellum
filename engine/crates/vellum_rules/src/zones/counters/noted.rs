//! What a game with a card that asks keeps of the counters put on permanents this turn.
//!
//! Implements: none. Notes what its parent module puts (CR 122.6).

use vellum_card::Span;
use vellum_kernel::memos::ObjectMarks;

use crate::fixed::Full;
use crate::layout::{Layout, Number as _, UnsignedNumber as _};
use crate::state::{Count, CounterKind, ObjectRef, State};
use crate::table::{Capability, GameTable};

/// Notes for the rest of the turn that `amount` counters of `kind` were put on the permanent
/// `object`, once the triggers of the placement are matched, so that a trigger that asks for the
/// first time finds only earlier ones. The permanent is marked ([`ObjectMarks::COUNTERS_PUT`],
/// [`ObjectMarks::PLUS_ONE_PUT`]), and the counters are counted for its controller
/// ([`Count::CountersPut`]). Each is written only in a game with a card that asks. Nothing is
/// noted of an object that has left the battlefield. Each token of a stack is given `amount`.
#[inline]
pub(crate) fn note_put<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    object: ObjectRef<L>,
    kind: CounterKind,
    amount: L::Count,
) -> Result<(), Full> {
    let slot = object.slot;
    if !s.is_current(object) || !s.object(slot).on_battlefield() {
        return Ok(());
    }
    let plus_one = kind == CounterKind::PlusOne;
    if t.can(Capability::FirstCounters) {
        s.mark(slot, ObjectMarks::COUNTERS_PUT)?;
        if plus_one {
            s.mark(slot, ObjectMarks::PLUS_ONE_PUT)?;
        }
    }
    for (count, counted) in [
        (Count::CountersPut, true),
        (Count::PlusOneCountersPut, plus_one),
    ] {
        if counted && t.tally_place(count, Span::ThisTurn).is_some() {
            let all = amount.to_u64().saturating_mul(s.multiplicity(slot));
            let all = L::Count::try_from_u64(all).ok_or(Full::here())?;
            s.count_by(t, count, s.controller(slot), all)?;
        }
    }
    Ok(())
}
