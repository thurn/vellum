//! "Whenever you become the target of a spell or ability", or of a spell alone: what the ability
//! records.
//!
//! Implements: none. The trigger module declares the rules of trigger events (CR 603.2).

use vellum_kernel::listener::ClassifiedTrigger;

use crate::ids::Seat;
use crate::layout::{Layout, Number as _};
use crate::replacement::event::MatchedEvent;
use crate::state::TriggerInfo;

/// Whether an ability of `you` that `classified` describes fires on a player becoming a target,
/// and what it records: the spell or ability that targeted, a spell as its object and an ability,
/// which is no object, by its place on the stack, with that spell's or ability's controller.
#[cold]
#[inline(never)]
pub(super) fn fires<L: Layout>(
    classified: &ClassifiedTrigger,
    you: Seat,
    e: &MatchedEvent<L>,
) -> Option<TriggerInfo<L>> {
    let &MatchedEvent::PlayerTargeted {
        player,
        controller,
        spell,
        place,
    } = e
    else {
        return None;
    };
    let &ClassifiedTrigger::YouTargeted { spell_only } = classified else {
        return None;
    };
    if player != you || (spell_only && spell.is_none()) {
        return None;
    }
    let info = TriggerInfo::new(spell, controller, L::Count::ZERO);
    Some(if spell.is_some() {
        info
    } else {
        info.with_stack_entry(place.into())
    })
}
