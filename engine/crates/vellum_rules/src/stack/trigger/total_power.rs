//! The total power of the permanents that die together, for "whenever one or more ... die, create a
//! token with power and toughness each equal to the total power of those creatures"
//! ([`crate::card::TriggerEvent::DiesTotalingPower`]).
//!
//! Implements: none. The trigger module declares the rules of triggers that look back (CR 603.10).

use vellum_card::Types;
use vellum_kernel::Number as _;

use super::times::Caused;
use crate::card::Trigger;
use crate::fixed::Full;
use crate::layout::Layout;
use crate::state::{State, TriggerInfo, Zone};
use crate::table::GameTable;

/// What a trigger keeps of the event, and what caused it.
type Kept<L> = (TriggerInfo<L>, Caused<L>);

/// What `trigger`, a [`crate::card::TriggerEvent::DiesTotalingPower`] ability, keeps of `dying`, the
/// permanents it is about, and what caused it to trigger, or `None` if there are none. All of them
/// are still on the battlefield, so each power is what it was just before the event (see
/// [CR 603.10a]): "Some zone-change triggers look back in time." A negative power lowers the
/// total, and a total below 0 is 0 (see [CR 107.1b]): "If a calculation that would determine the
/// result of an effect yields a negative number, zero is used instead". Each token of a stack adds
/// its own.
///
/// A creature among them is what caused it, where there is one, for an effect that asks whether a
/// creature dying did.
///
/// [CR 603.10a]: https://yawgatog.com/resources/magic-rules/#R60310a
/// [CR 107.1b]: https://yawgatog.com/resources/magic-rules/#R1071b
#[cold]
#[inline(never)]
pub(super) fn of_dying<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    trigger: &Trigger,
    dying: impl Iterator<Item = L::Slot>,
) -> Result<Option<Kept<L>>, Full> {
    let mut total = 0_i64;
    let mut cause: Option<(L::Slot, bool)> = None;
    for slot in dying {
        let each = i64::try_from(s.multiplicity(slot)).map_err(|_| Full::here())?;
        let power = (s.power(t, slot).to_i64().checked_mul(each)).ok_or(Full::here())?;
        total = total.checked_add(power).ok_or(Full::here())?;
        let creature = s.derived(slot).types.contains(Types::CREATURE);
        if cause.is_none_or(|(_, before)| creature && !before) {
            cause = Some((slot, creature));
        }
    }
    let Some((slot, _)) = cause else {
        return Ok(None);
    };
    let total = L::Count::try_from_i64(total.max(0)).ok_or(Full::here())?;
    let info = TriggerInfo::new(None, s.controller(slot), total);
    let caused = Caused::leaving(trigger, s.object_ref(slot), Zone::Graveyard);
    Ok(Some((info, caused)))
}
