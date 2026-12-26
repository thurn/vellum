//! "When an exiled card enters under your control this way": the delayed abilities that wait for
//! what was exiled until a permanent leaves the battlefield to return
//! ([`TriggerEvent::ReturnedByThis`]).
//!
//! Implements: none. The parent module declares the rules of delayed triggers (CR 603.7).

use vellum_kernel::Number as _;

use crate::bitboard::Bitboard;
use crate::card::TriggerEvent;
use crate::filter::is_for;
use crate::fixed::Full;
use crate::layout::Layout;
use crate::stack::trigger;
use crate::state::{DelayedTrigger, ObjectRef, PendingTrigger, State, TriggerInfo, Zone};
use crate::table::GameTable;

/// A waiting ability, and the cards about to return that it is about.
pub(crate) type Waiting<L> = (DelayedTrigger<L>, Bitboard<<L as Layout>::Slot>);

/// The abilities that wait for any of `returning`, cards in exile that are about to return
/// because a permanent left the battlefield, each with those it carries. Read before they move,
/// since each becomes a new object then (see CR 400.7).
#[cold]
#[inline(never)]
pub(crate) fn waiting_for<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    returning: Bitboard<L::Slot>,
) -> Vec<Waiting<L>> {
    (s.delayed().iter())
        .filter(|d| {
            !d.of.ability.is_earthbend()
                && trigger::ability(t, &d.of)
                    .trigger()
                    .is_some_and(|trigger| trigger.event == TriggerEvent::ReturnedByThis)
        })
        .filter_map(|&d| {
            let about = carried(s, &d) & returning;
            (!about.is_empty()).then_some((d, about))
        })
        .collect()
}

/// The cards `d` carries that are still in exile as the objects they were.
fn carried<L: Layout>(s: &State<L>, d: &DelayedTrigger<L>) -> Bitboard<L::Slot> {
    let carried = if d.info.carries_group() {
        s.carried_group(d.info)
    } else {
        (d.info.object.filter(|&card| s.is_current(card)))
            .map_or(Bitboard::EMPTY, |card| s.exiled_together(card.slot))
    };
    carried & s.in_zone(Zone::Exile)
}

/// Whether `d` waits for what returns as `leaving`, its source, leaves the battlefield, and none of
/// it is in exile any more: it was all tokens, say, which ceased to exist. Such an ability can never
/// trigger, so it ends as its source leaves.
pub(super) fn waits_for_nothing<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    d: &DelayedTrigger<L>,
    leaving: ObjectRef<L>,
) -> bool {
    d.of.source == Some(leaving)
        && !d.of.ability.is_earthbend()
        && trigger::ability(t, &d.of)
            .trigger()
            .is_some_and(|trigger| trigger.event == TriggerEvent::ReturnedByThis)
        && carried(s, d).is_empty()
}

/// Has each ability of `waiting` trigger, now that its cards have returned, if one of them
/// entered under the control of a player it names. It triggers once, and of several that entered
/// together its controller chooses the one it is about (see CR 603.7b): "If its trigger event
/// occurs more than once simultaneously and the ability doesn't have a stated duration, the
/// controller of the delayed triggered ability chooses which event causes the ability to
/// trigger." So one trigger waits for each such card, and the player's choice of which waiting
/// trigger goes on the stack first is that choice: the others are then discarded
/// ([`discard_others`]). They share an amount no other ability's have. An ability none of whose
/// cards entered so has nothing left to wait for, since all of them return at once, and ends too.
#[cold]
#[inline(never)]
pub(crate) fn fire<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    waiting: &[Waiting<L>],
) -> Result<(), Full> {
    for (number, &(d, about)) in waiting.iter().enumerate() {
        let you = d.of.controller.seat();
        let Some(trigger) = trigger::ability(t, &d.of).trigger() else {
            continue;
        };
        if let Some(at) = s.delayed().iter().position(|&other| other == d) {
            s.remove_delayed(at);
        }
        let number = L::Count::try_from_u64(number as u64).ok_or(Full::here())?;
        // In battlefield order, so that they wait in the same order every run.
        for index in 0..s.battlefield().len() {
            let slot = s.battlefield()[index];
            if !about.contains(slot)
                || !is_for(&trigger.whose, s.controller(slot), you)
                || trigger::entry_is_silent(s, t, slot, d.of.source)
            {
                continue;
            }
            let pending = PendingTrigger {
                of: d.of,
                info: TriggerInfo::new(Some(s.object_ref(slot)), you, number),
                words: None,
                batch: Default::default(),
            };
            trigger::enqueue_reflexive(s, t, pending)?;
        }
    }
    Ok(())
}

/// Discards the waiting triggers that stand for another card that the ability of `placed`, just
/// put on the stack, could have been about ([`fire`]).
#[cold]
#[inline(never)]
pub(crate) fn discard_others<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    placed: &PendingTrigger<L>,
) {
    let returned = !placed.of.ability.is_earthbend()
        && (trigger::ability(t, &placed.of).trigger())
            .is_some_and(|trigger| trigger.event == TriggerEvent::ReturnedByThis);
    if returned {
        s.discard_triggers_like(placed);
    }
}
