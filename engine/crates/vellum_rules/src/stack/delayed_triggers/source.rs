//! "When this creature becomes untapped or you lose control of this creature, exile that creature":
//! the delayed abilities that wait for something to happen to their own source
//! ([`vellum_card::Trigger::NEXT_UNTAPPED_OR_LOST`]).
//!
//! Implements: none. The parent module declares the rules of delayed triggers (CR 603.7).

use vellum_card::{Players, TriggerEvent};

use crate::bitboard::Bitboard;
use crate::filter::is_for;
use crate::layout::Layout;
use crate::stack::trigger;
use crate::state::{AbilityRef, DelayedTrigger, ObjectRef, State, TriggeredAbility, Zone};
use crate::table::{Capability, GameTable};

/// Whether the delayed ability `of` waits for something to happen to its own source.
pub(super) fn waits_on_it<L: Layout>(t: &GameTable, of: &AbilityRef<L, TriggeredAbility>) -> bool {
    !of.ability.is_earthbend()
        && (trigger::ability(t, of).trigger())
            .is_some_and(vellum_card::Trigger::waits_on_its_source)
}

/// Whether `of`, about to be created, waits for its own source, which has left the battlefield.
/// Nothing can happen to that source any more, so no ability is created. Coffin Queen's ruling: "If
/// Coffin Queen leaves the battlefield before its ability resolves, the delayed trigger condition
/// can never be fulfilled, so the creature will not be exiled."
pub(super) fn is_too_late<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    of: &AbilityRef<L, TriggeredAbility>,
) -> bool {
    waits_on_it(t, of)
        && !of.source.is_some_and(|source| {
            s.is_current(source) && s.object(source.slot).zone() == Zone::Battlefield
        })
}

/// Whether the duration of `of`, "for as long as [this permanent] remains tapped"
/// ([`vellum_card::Duration::WhileSource`]), is over or never began, as an effect with one is
/// over (see [CR 611.2b]): "If the 'for as long as' duration never starts, the effect does nothing." An
/// ability with another duration, or none, is not over.
///
/// [CR 611.2b]: https://yawgatog.com/resources/magic-rules/#R6112b
pub(super) fn is_over<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    of: &AbilityRef<L, TriggeredAbility>,
) -> bool {
    if of.ability.is_earthbend() {
        return false;
    }
    let until = trigger::ability(t, of).trigger().and_then(|t| t.until);
    let Some(vellum_card::Duration::WhileSource(bound)) = until else {
        return false;
    };
    let source = of.source.filter(|&source| s.is_current(source));
    let Some(slot) = source.map(|source| source.slot) else {
        return true;
    };
    // A permanent that phased out remains, but "for as long as" ends (see CR 702.26f).
    let gone = if bound.until_leaves {
        s.object(slot).zone() != Zone::Battlefield
    } else {
        s.permanent_at(slot).is_none()
    };
    gone || (bound.tapped && !s.object(slot).is_tapped())
        || (bound.you_control && s.controller(slot) != of.controller.seat())
}

/// Whether `d` lasts "for as long as that Attraction is on the battlefield"
/// ([`vellum_card::Duration::WhileFirstCarriedRemains`]) and that is over: the permanent it is about
/// has left the battlefield or phased out (see CR 702.26f), or nothing is left of what it carries
/// beside that permanent, such as a card that left exile, so its effect could do nothing.
fn first_carried_is_gone<L: Layout>(s: &State<L>, t: &GameTable, d: &DelayedTrigger<L>) -> bool {
    if d.of.ability.is_earthbend()
        || (trigger::ability(t, &d.of).trigger()).is_none_or(|trigger| {
            trigger.until != Some(vellum_card::Duration::WhileFirstCarriedRemains)
        })
    {
        return false;
    }
    let first = s.first_carried(d.info);
    !first.any(|slot| s.permanent_at(slot).is_some())
        || (s.carried_group(d.info) & !first).is_empty()
}

/// Ends each ability whose duration was bound to its source, or to a permanent it carries, and
/// [is over](is_over), before any
/// player would receive priority and before the event of a step is matched. One that ended never
/// triggers again, even if its source becomes tapped again (see CR 603.7b).
#[inline]
pub(crate) fn end_unbound<L: Layout>(s: &mut State<L>, t: &GameTable) {
    if !s.delayed().is_empty() && t.can(Capability::DelaysWhileExiled) {
        end_over(s, t);
    }
}

#[cold]
#[inline(never)]
fn end_over<L: Layout>(s: &mut State<L>, t: &GameTable) {
    let over: Vec<_> = (s.delayed().iter())
        .filter(|d| is_over(s, t, &d.of) || first_carried_is_gone(s, t, d))
        .copied()
        .collect();
    if !over.is_empty() {
        s.retain_delayed(|d| !over.contains(d));
    }
}

/// Whether `d` triggers as its source, the permanent `leaving`, leaves the battlefield: its
/// controller controlled that permanent, and no longer does.
pub(super) fn loses_it<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    d: &DelayedTrigger<L>,
    leaving: ObjectRef<L>,
) -> bool {
    let you = d.of.controller.seat();
    let from = s.controller(leaving.slot);
    d.of.source == Some(leaving)
        && waits_on_it(t, &d.of)
        && (trigger::ability(t, &d.of).trigger()).is_some_and(|trigger| {
            trigger.events().any(|event| {
                matches!(event.event, TriggerEvent::ControlChanges { from: losing }
                    if event.whose == Players::EachPlayer && is_for(&losing, from, you))
            })
        })
}

/// Ends the abilities that wait for something to happen to their own source and can do nothing any
/// more as the permanents of `leaving` leave the battlefield together: what they carry leaves, or
/// their source does under another player's control. Coffin Queen's ruling: "If the creature put
/// onto the battlefield leaves the battlefield, the tracking effect ends".
pub(super) fn end_idle<L: Layout>(s: &mut State<L>, t: &GameTable, leaving: Bitboard<L::Slot>) {
    let left = |s: &State<L>, object: Option<ObjectRef<L>>| {
        object.filter(|&object| leaving.contains(object.slot) && s.is_current(object))
    };
    let idle: Vec<_> = (s.delayed().iter())
        .filter(|d| waits_on_it(t, &d.of))
        .filter(|d| {
            let leaves = (trigger::ability(t, &d.of).trigger())
                .is_some_and(|trigger| trigger.events().any(|e| e.event == TriggerEvent::Leaves));
            // Several objects are all to leave, as nothing can happen to the ones that have.
            let carried_leaves = if d.info.carries_group() {
                (s.carried_group(d.info) & !leaving) == Bitboard::EMPTY
            } else {
                left(s, d.info.object).is_some()
            };
            carried_leaves
                || left(s, d.of.source).is_some_and(|source| !leaves && !loses_it(s, t, d, source))
        })
        .copied()
        .collect();
    if !idle.is_empty() {
        s.retain_delayed(|d| !idle.contains(d));
    }
}
