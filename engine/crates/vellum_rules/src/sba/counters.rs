//! The state-based action that removes +1/+1 and -1/-1 counters in pairs (see CR 704.5q).
//!
//! Implements: none. The state-based actions module declares the rule.

use crate::fixed::Full;
use crate::layout::Layout;
use crate::replacement::event::{self, Sink};
use crate::state::{CounterKind, State, Zone};
use crate::table::GameTable;

/// Removes +1/+1 and -1/-1 counters in pairs ([CR 704.5q]): "If a permanent has both a +1/+1
/// counter and a -1/-1 counter on it, N +1/+1 and N -1/-1 counters are removed from it, where N
/// is the smaller of the number of +1/+1 and -1/-1 counters on it." The pairs change no
/// permanent's power or toughness, so they change nothing about which creatures die. They do
/// change what a dying creature's modular, persist or undying reads ([CR 704.8]): "If a
/// state-based action results in a permanent leaving the battlefield at the same time other
/// state-based actions were performed, that permanent's last known information is derived from
/// the game state before any of those state-based actions were performed." So [`super::check`] calls
/// this only when its actions move no permanent. Returns whether any were removed. Only a game
/// with a face that places -1/-1 counters looks ([`crate::table::Capability::CounterAnnihilation`]).
///
/// [CR 704.5q]: https://yawgatog.com/resources/magic-rules/#R7045q
/// [CR 704.8]: https://yawgatog.com/resources/magic-rules/#R7048
#[cold]
#[inline(never)]
pub(super) fn annihilate<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
) -> Result<bool, Full> {
    if !s.any_counter_pair() {
        return Ok(false);
    }
    let mut removed = false;
    let mut permanents = s.permanents_in(s.in_zone(Zone::Battlefield));
    while let Some(permanent) = s.next_permanent(&mut permanents) {
        let slot = permanent.slot();
        let pairs = s
            .counters_of(slot, CounterKind::PlusOne)
            .min(s.counters_of(slot, CounterKind::MinusOne));
        if vellum_kernel::Number::is_zero(pairs) {
            continue;
        }
        for kind in [CounterKind::PlusOne, CounterKind::MinusOne] {
            let Some(object) = s.current(crate::state::ObjectRef::from(permanent)) else {
                break;
            };
            crate::zones::counters::note_removed(s, t, slot, kind, pairs)?;
            let layered = s.layers_read_counters(t, slot, kind);
            let e = s.remove_counters(object, kind, pairs, layered);
            event::settle(s, t, sink, e)?;
        }
        removed = true;
    }
    Ok(removed)
}
