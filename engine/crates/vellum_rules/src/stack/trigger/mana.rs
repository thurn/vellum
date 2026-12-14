//! Trigger matching for tapping a permanent for mana ([`crate::card::TriggerEvent::TappedForMana`]).
//!
//! Implements: none. Matches tapping a permanent for mana against listeners (see CR 106.12).

use super::match_kind;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::replacement::event::MatchedEvent;
use crate::state::{ObjectRef, State};
use crate::table::GameTable;

/// Matches `player` tapping `object` for mana — activating a mana ability of `object` whose cost
/// includes `{T}` that resolves and produces mana (see [CR 106.12a]: "An ability that triggers
/// whenever a permanent 'is tapped for mana' or is tapped for mana of a specified type triggers
/// whenever such a mana ability resolves and produces mana or the specified type of mana.").
///
/// Callers test `t.listens_anywhere().hears(EventKind::TappedForMana)` first so games with no
/// such trigger pay only that test.
///
/// [CR 106.12a]: https://yawgatog.com/resources/magic-rules/#R10612a
#[cold]
#[inline(never)]
pub(crate) fn tapped_for_mana<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    object: ObjectRef<L>,
    player: Seat,
) -> Result<(), Full> {
    match_kind(s, t, &MatchedEvent::TappedForMana { object, player })
}
