//! Whether the player a permanent enters under controls enough of something, for "enters tapped
//! unless you control two or fewer other lands".
//!
//! Implements: none. Answers a condition of the replacements the parent module applies.

use crate::card::Types;
use crate::filter::Evaluate;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::State;
use crate::table::GameTable;

/// Whether a land `controller` puts onto the battlefield finds them controlling `n` or fewer
/// other lands, for "enters tapped unless you control [n] or fewer other lands". It is not yet
/// on the battlefield, so every land counted is another land.
pub(crate) fn few_other_lands<L: Layout>(s: &State<L>, controller: Seat, n: u8) -> bool {
    let mut total = 0u64;
    for &p in s.battlefield() {
        let d = s.derived(p);
        if d.controller == controller && d.types.contains(Types::LAND) {
            total = total.saturating_add(s.multiplicity(p));
            if total > u64::from(n) {
                return false;
            }
        }
    }
    true
}

/// Whether `controller` controls `n` or more permanents that `filter` accepts, read for them,
/// for "enters tapped unless you control three or more other Islands". A land checks this as
/// it enters, so it counts only the permanents already on the battlefield. The rulings of
/// such lands say so: "As these lands are entering the battlefield, they check for lands that
/// are already on the battlefield. They won't see lands that are entering the battlefield at
/// the same time". The entering permanent is not yet there, so every permanent counted is
/// "other". Its own text changes do not apply to the filter until it is on the battlefield.
#[cold]
#[inline(never)]
pub(crate) fn controls_at_least<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    controller: Seat,
    n: u8,
    filter: &crate::filter::Filter,
) -> bool {
    if n == 0 {
        return true;
    }
    let words = crate::card::Words::NONE;
    let mut total = 0u64;
    for &p in s.battlefield() {
        if s.derived(p).controller == controller && filter.matches(s, t, p, controller, &words) {
            total = total.saturating_add(s.multiplicity(p));
            if total >= u64::from(n) {
                return true;
            }
        }
    }
    false
}
