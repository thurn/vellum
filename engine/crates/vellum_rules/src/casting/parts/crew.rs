//! Paying a part measured in total power: crew's and saddle's taps.
//!
//! Implements: none. Pays one creature toward the cost its parent module asks for.

use super::decision::pay_with;
use crate::card::CostAction;
use crate::continuous::rule_change::crew_power;
use crate::fixed::Full;
use crate::layout::Layout;
use crate::replacement::event::Sink;
use crate::state::State;
use crate::table::GameTable;

/// Taps one creature for a part measured in total power, as crewing or saddling does, and
/// returns the power still needed. The creature counts as [`crew_power`] says. See CR 702.122b: "A creature 'crews a Vehicle' when it's
/// tapped to pay the cost to activate a Vehicle's crew ability." The power left floors at 0
/// once met.
pub(super) fn pay_with_power<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    action: CostAction,
    slot: L::Slot,
    left: u8,
) -> Result<u8, Full> {
    let slot = crate::zones::tokens::stack::split_one(s, sink, slot)?;
    let power = crew_power(s, t, slot);
    pay_with(s, t, sink, action, slot)?;
    crate::stack::trigger::tapped_for_mount(s, t, slot)?;
    Ok(left - u8::try_from(power.min(u64::from(left))).expect("bounded by the remaining cost"))
}
