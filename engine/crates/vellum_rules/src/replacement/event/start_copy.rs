//! A permanent's copy effect as it arrives, and the ability its choice makes trigger.
//!
//! Implements: none. Starts the copy that [`crate::replacement`] chose, and queues the trigger
//! that [`crate::stack::delayed_triggers`] defines.

use vellum_kernel::Number as _;
use vellum_kernel::event::{EntersAs, LinkedCopy, Sink};
use vellum_kernel::layout::Queue as _;
use vellum_kernel::reference::Permanent;

use crate::fixed::Full;
use crate::layout::Layout;
use crate::stack::trigger;
use crate::state::{AbilityRef, PendingTrigger, State, TriggerInfo, TriggeredAbility};
use crate::table::GameTable;

/// Starts the copy effect of the permanent that just arrived, if it chose to enter as a copy
/// ([`Sink::copies`]), before the layers or any trigger look at it (see [CR 707.5]): "It
/// doesn't enter the battlefield, and then become a copy of that permanent. ... Also, any
/// enters-the-battlefield triggered abilities of the copy will have a chance to trigger."
///
/// [CR 707.5]: https://yawgatog.com/resources/magic-rules/#R7075
#[cold]
#[inline(never)]
pub(super) fn start_copy<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    permanent: Permanent<L>,
) -> Result<(), Full> {
    let slot = permanent.slot();
    let Some(i) = sink
        .copies
        .iter()
        .position(|entering| entering.copier == slot)
    else {
        return Ok(());
    };
    let EntersAs { values, linked, .. } = sink.copies.remove(i);
    s.enter_as_copy(permanent, values)?;
    match linked {
        Some(linked) => when_you_do(s, t, slot, linked),
        None => Ok(()),
    }
}

/// Has the ability linked to the choice of what to copy trigger (see [CR 603.12]). It
/// triggers on the choice made as the permanent entered. Its event is about the copied
/// object, which it finds only while that object is where it was chosen (see CR 400.7).
///
/// [CR 603.12]: https://yawgatog.com/resources/magic-rules/#R60312
fn when_you_do<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    slot: L::Slot,
    linked: LinkedCopy<L>,
) -> Result<(), Full> {
    let player = linked.controller;
    let pending = PendingTrigger {
        of: AbilityRef {
            source: Some(s.object_ref(slot)),
            card: linked.card,
            face: linked.face,
            ability: TriggeredAbility::own(linked.ability),
            controller: player.into(),
        },
        info: TriggerInfo::new(Some(linked.copied), player, L::Count::ZERO),
        words: None,
        batch: Default::default(),
    };
    trigger::enqueue(s, t, pending)
}
