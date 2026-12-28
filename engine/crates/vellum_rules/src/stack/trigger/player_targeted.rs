//! "Whenever you become the target of a spell or ability", or of a spell alone, and "whenever a
//! spell or ability is put onto the stack": what the ability records.
//!
//! Implements: none. The trigger module declares the rules of trigger events (CR 603.2).

use vellum_kernel::listener::{ClassifiedTrigger, TargetedTrigger};

use crate::ids::Seat;
use crate::layout::{Layout, Number as _};
use crate::replacement::event::MatchedEvent;
use crate::state::{ObjectRef, TriggerInfo};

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
    let fires = if let ClassifiedTrigger::YouTargeted { spell_only } = *classified {
        player == you && !(spell_only && spell.is_none())
    } else {
        // "A player or permanent", whichever player, of an ability and never a spell.
        matches!(
            classified,
            ClassifiedTrigger::Targeted(TargetedTrigger::PlayerOrPermanentOfAbility)
        ) && spell.is_none()
    };
    if !fires {
        return None;
    }
    Some(recorded(spell, controller, place))
}

/// What an ability about a spell or ability that `controller` controls records of it: `spell` as its
/// object, or an ability, which is no object, by its `place` on the stack.
pub(super) fn recorded<L: Layout>(
    spell: Option<ObjectRef<L>>,
    controller: Seat,
    place: L::Index,
) -> TriggerInfo<L> {
    let info = TriggerInfo::new(spell, controller, L::Count::ZERO);
    if spell.is_some() {
        info
    } else {
        info.with_stack_entry(place.into())
    }
}
