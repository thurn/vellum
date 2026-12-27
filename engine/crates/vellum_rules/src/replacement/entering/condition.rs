//! Whether the condition of an entering replacement holds as an object enters the battlefield.
//!
//! Implements: none. Coordinates with its parent module, which declares the entering rules.

use vellum_card::Condition;

use crate::card::Ability;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::replacement::event::Entry;
use crate::state::{State, Zone};
use crate::table::GameTable;

/// Whether the condition of `ability`, a replacement of the object in `slot` entering under
/// `controller`, holds as it would enter. Which costs its spell paid is read of how it enters:
/// the permanent does not remember them yet. (See [CR 702.33d] for "if it was kicked".)
///
/// [CR 702.33d]: https://yawgatog.com/resources/magic-rules/#R70233d
#[cold]
#[inline(never)]
pub(super) fn holds<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    controller: Seat,
    entry: &Entry<L>,
    ability: &Ability,
) -> bool {
    match ability.condition() {
        None => true,
        Some(condition) => entry_condition_holds(s, t, slot, controller, entry, condition),
    }
}

/// Evaluates `condition` for an entering replacement of `slot` under `controller`, reading
/// paid casting options from `entry.paid`, X from `entry.x` (see CR 107.3m) and cast-time snapshots only from a spell still on
/// the stack that its controller cast (see CR 614.1c, see CR 707.10).
fn entry_condition_holds<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    controller: Seat,
    entry: &Entry<L>,
    condition: &Condition,
) -> bool {
    if let Condition::Paid(kind) = condition {
        return entry.paid.contains(*kind);
    }
    if let Condition::Not(inner) = condition {
        return !entry_condition_holds(s, t, slot, controller, entry, inner);
    }
    if let Condition::Any(parts) = condition {
        return parts
            .iter()
            .any(|part| entry_condition_holds(s, t, slot, controller, entry, part));
    }
    if let Condition::All(parts) = condition {
        return parts
            .iter()
            .all(|part| entry_condition_holds(s, t, slot, controller, entry, part));
    }
    if matches!(condition, Condition::AsCast(_)) {
        return s.object(slot).zone() == Zone::Stack
            && s.spell_taken_from(slot).is_none()
            && crate::interpret::holds_for(s, t, slot, controller, condition);
    }
    crate::interpret::entering::holds(s, t, slot, controller, condition, entry.x)
}
