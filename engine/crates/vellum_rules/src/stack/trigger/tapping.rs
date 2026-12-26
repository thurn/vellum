//! Matching a permanent that turns sideways or upright again: it becomes tapped or untapped, or a
//! player taps it.
//!
//! Implements: none. The trigger module declares the rules of trigger events (see CR 603.2).

use vellum_kernel::Number as _;
use vellum_kernel::listener::ClassifiedTrigger;

use super::subject::MatchSubject;
use crate::card::Words;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::replacement::event::MatchedEvent;
use crate::state::{ObjectRef, TriggerInfo};

/// Whether a trigger on `object` turning fires. The subject is matched with the permanent as it
/// is now, just after it turned: a creature that stopped being a Dwarf before it became tapped
/// does not trigger "whenever a Dwarf you control becomes tapped".
///
/// The player of "becomes tapped" and "becomes untapped" is the permanent's controller. That of
/// "you tap an untapped creature" is the player who tapped it, which `whose` accepts: the
/// controller of the resolving spell or ability that did, and otherwise the permanent's
/// controller. Every tap here is of a permanent that was untapped (see [CR 701.26a]): "Only
/// untapped permanents can be tapped."
///
/// [CR 701.26a]: https://yawgatog.com/resources/magic-rules/#R70126a
pub(super) fn turned<L: Layout>(
    subject: &MatchSubject<'_, L>,
    classified: &ClassifiedTrigger,
    e: &MatchedEvent<L>,
    object: ObjectRef<L>,
    whose: impl Fn(Seat) -> bool,
    words: impl FnOnce() -> Words,
) -> Option<TriggerInfo<L>> {
    let controller = subject.state.controller(object.slot);
    let player = match (classified, e) {
        (ClassifiedTrigger::Tapped, MatchedEvent::Tapped { .. })
        | (ClassifiedTrigger::Untapped, MatchedEvent::Untapped { .. }) => controller,
        (ClassifiedTrigger::TappedNotAttacking, MatchedEvent::Tapped { .. })
            if !subject.state.taps_attackers() =>
        {
            controller
        }
        (ClassifiedTrigger::Taps, MatchedEvent::Tapped { by, .. }) => {
            let tapper = by.unwrap_or(controller);
            if !whose(tapper) {
                return None;
            }
            tapper
        }
        _ => return None,
    };
    subject
        .matches(object, words)
        .then(|| TriggerInfo::new(Some(object), player, L::Count::ZERO))
}
