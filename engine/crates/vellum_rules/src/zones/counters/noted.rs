//! What a game with a card that asks keeps of the counters put on permanents this turn.
//!
//! Implements: none. Notes what its parent module puts (CR 122.6).

use vellum_card::{Span, Types};
#[cfg(doc)]
use vellum_kernel::memos::Met;
use vellum_kernel::memos::ObjectMarks;

use crate::continuous::layers;
use crate::fixed::Full;
use crate::layout::{Layout, Number as _, UnsignedNumber as _};
use crate::stack::trigger::Placement;
use crate::state::{Count, CounterKind, State};
use crate::table::{Capability, GameTable};

/// Notes for the rest of the turn the counters of `placed`, all put on permanents at one time, once
/// the triggers of the placements are matched, so that a trigger that asks for the first time finds
/// only earlier ones. Each permanent is marked ([`ObjectMarks::COUNTERS_PUT`],
/// [`ObjectMarks::PLUS_ONE_PUT`]), and the counters are counted for its controller
/// ([`Count::CountersPut`]). +1/+1 counters put on a creature are counted for the player who put
/// them, too ([`Count::PlusOnePutOnCreatures`]): the permanent's controller, for a placement that
/// names nobody (see CR 122.6a). Those among them that the player put on a creature they control are
/// counted once more ([`Count::PlusOnePutOnOwnCreatures`]). The kinds of permanent the counters
/// were put on are noted of the player who put them ([`Count::CounteredKinds`]). Each permanent remembers the player who
/// put them ([`note_putters`]). Each is written only in a game with a
/// card that asks. Nothing is noted of an object that has left the battlefield. Each token of a
/// stack is given its amount.
///
/// A count that a static ability reads makes the layer results stale, so every permanent is read
/// before anything is counted, and the results are refreshed after, for the next instruction of the
/// ability that put the counters.
#[inline]
pub(crate) fn note_put<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    placed: &[Option<Placement<L>>],
) -> Result<(), Full> {
    if t.can(Capability::FirstCounters) {
        for &(object, kind, amount, _) in placed.iter().flatten() {
            if s.is_current(object) && s.object(object.slot).on_battlefield() && !amount.is_zero() {
                s.mark(object.slot, ObjectMarks::COUNTERS_PUT)?;
                if kind == CounterKind::PlusOne {
                    s.mark(object.slot, ObjectMarks::PLUS_ONE_PUT)?;
                }
            }
        }
    }
    if (t.tallies().met().iter()).any(|met| met.is_of_counters()) {
        note_putters(s, t, placed)?;
    }
    let asked = |count| t.tally_place(count, Span::ThisTurn).is_some();
    if asked(Count::CountersPut)
        || asked(Count::PlusOneCountersPut)
        || asked(Count::PlusOnePutOnCreatures)
        || asked(Count::PlusOnePutOnOwnCreatures)
        || asked(Count::CounteredKinds)
    {
        count_put(s, t, placed)?;
    }
    Ok(())
}

/// Has each permanent of `placed` remember the player who put the counters on it, for a card that
/// asks ([`Met::is_of_counters`]). A static ability that asks makes the layer results stale, so
/// they are refreshed after every permanent is read.
#[cold]
#[inline(never)]
fn note_putters<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    placed: &[Option<Placement<L>>],
) -> Result<(), Full> {
    let mut put = Vec::new();
    for &(object, kind, amount, by) in placed.iter().flatten() {
        let slot = object.slot;
        if s.is_current(object) && s.object(slot).on_battlefield() && !amount.is_zero() {
            put.push((slot, kind, by.unwrap_or_else(|| s.controller(slot))));
        }
    }
    for (slot, kind, putter) in put {
        s.note_counter_put(t, slot, kind, putter)?;
    }
    layers::rederive(s, t)
}

/// Counts the counters of `placed` for the players [`note_put`] says. A count the game doesn't keep
/// has no place, and counting it does nothing.
#[cold]
#[inline(never)]
fn count_put<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    placed: &[Option<Placement<L>>],
) -> Result<(), Full> {
    let mut put = Vec::new();
    let mut kinds = Vec::new();
    for &(object, kind, amount, by) in placed.iter().flatten() {
        let slot = object.slot;
        if !s.is_current(object) || !s.object(slot).on_battlefield() {
            continue;
        }
        let all = amount.to_u64().saturating_mul(s.multiplicity(slot));
        let all = L::Count::try_from_u64(all).ok_or(Full::here())?;
        let controller = s.controller(slot);
        put.push((Count::CountersPut, controller, all));
        if !t.tallies().countered_filters().is_empty() && !amount.is_zero() {
            let putter = by.unwrap_or(controller);
            kinds.push((putter, s.countered_kinds_of(t, putter, slot)?));
        }
        if kind == CounterKind::PlusOne {
            put.push((Count::PlusOneCountersPut, controller, all));
            if s.derived(slot).types.contains(Types::CREATURE) {
                let putter = by.unwrap_or(controller);
                put.push((Count::PlusOnePutOnCreatures, putter, all));
                if putter == controller {
                    put.push((Count::PlusOnePutOnOwnCreatures, putter, all));
                }
            }
        }
    }
    for (count, player, all) in put {
        s.count_by(t, count, player, all)?;
    }
    for (putter, kinds) in kinds {
        s.note_countered_kinds(t, putter, kinds)?;
    }
    layers::rederive(s, t)
}
