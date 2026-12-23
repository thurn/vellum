//! Mana expended casting spells this turn: tracks `Count::ManaSpentOnSpells` during spell
//! cost payment (see [CR 601.2h]) and raises expend triggers when a threshold is crossed.
//!
//! Implements: CR 700.14
//!
//! [CR 700.14]: https://yawgatog.com/resources/magic-rules/#R70014
//! [CR 601.2h]: https://yawgatog.com/resources/magic-rules/#R6012h

use vellum_card::Span;
use vellum_kernel::Number as _;

use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::replacement::event::EventKind;
use crate::state::{Count, State};
use crate::table::GameTable;
use crate::replacement::event::Sink;

/// Records `spent`, mana actually spent paying a cost to cast a spell by `player`, into the
/// player's `Count::ManaSpentOnSpells` tally and raises an expend event when the tally rises.
///
/// [CR 700.14](https://yawgatog.com/resources/magic-rules/#R70014): "A player expends N if
/// they pay a cost to cast a spell and the amount of mana that player spent this turn to cast
/// spells prior to paying that cost was less than N and became at least N after paying that
/// cost."
#[cold]
#[inline(never)]
pub(super) fn record<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    player: Seat,
    spent: &[L::Mana; 6],
) -> Result<(), Full> {
    let mut total: i64 = 0;
    for &amount in spent {
        total = total.checked_add(amount.to_i64()).ok_or(Full::here())?;
    }
    if total <= 0 {
        return Ok(());
    }
    let by = L::Count::try_from_i64(total).ok_or(Full::here())?;
    let before = s.counted(t, Count::ManaSpentOnSpells, Span::ThisTurn, player);
    s.count_by(t, Count::ManaSpentOnSpells, player, by)?;
    let after = s.counted(t, Count::ManaSpentOnSpells, Span::ThisTurn, player);
    if t.listens_anywhere().hears(EventKind::Acted) {
        // The payment may have changed what is in force, as a Treasure sacrificed for mana
        // does, and the triggers are matched against what is in force now.
        crate::continuous::layers::refresh(s, t, sink)?;
        crate::stack::trigger::expended(s, t, player, before, after)?;
    }
    Ok(())
}
