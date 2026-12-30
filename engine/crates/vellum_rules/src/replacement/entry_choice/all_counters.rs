//! The counters removed as a permanent enters ([`vellum_card::EntryAction::RemoveAllCounters`],
//! [`vellum_card::EntryAction::RemoveEveryCounter`]): which permanents may be chosen, and the
//! removal, which counts the counters that left.
//!
//! Implements: none. The parent module says which rules ask for the choice.

use vellum_card::Filter;

use super::moves::apart;
use crate::bitboard::Bitboard;
use crate::filter::Evaluate;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::replacement::event::Sink;
use crate::state::{CounterKind, State};
use crate::table::GameTable;
use crate::zones::counters;
use vellum_kernel::Number as _;

/// The permanents, whoever controls them, that have a counter and that `filter` accepts for
/// `player`, but the one entering in `slot`. One with no counter is not offered, since choosing it
/// changes nothing.
pub(super) fn candidates<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    player: Seat,
    filter: &Filter,
) -> Bitboard<L::Slot> {
    let words = crate::card::Words::NONE;
    s.battlefield()
        .iter()
        .copied()
        .filter(|&p| {
            p != slot && s.counters(p).total() > 0 && filter.matches(s, t, p, player, &words)
        })
        .collect()
}

/// Removes every counter from each of `permanents` for the permanent in `slot` as it enters under
/// the control of `player`, and returns how many left (see CR 122.1). A counter that stays is not
/// one "removed this way".
pub(super) fn remove<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    (slot, player): (L::Slot, crate::ids::Seat),
    permanents: Bitboard<L::Slot>,
) -> Result<u32, Full> {
    let held = |s: &State<L>| {
        permanents.sum(|p| (s.counters(p).total()).saturating_mul(s.multiplicity(p)))
    };
    let before = held(s);
    let by = Some(player);
    apart(s, t, sink, slot, |game| {
        let mut left = game.state.permanents_in(permanents);
        while let Some(object) = game.state.next_permanent(&mut left) {
            for &kind in CounterKind::ALL {
                counters::remove(game, object, kind, L::Count::MAX, by)?;
            }
        }
        Ok(())
    })?;
    let after = held(s);
    u32::try_from(before.saturating_sub(after)).map_err(|_| Full::here())
}
