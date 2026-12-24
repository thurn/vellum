//! Whether a trigger on a door of a Room triggers on a door becoming unlocked.
//!
//! Implements: none. The trigger module declares the rules of trigger events (CR 603.2).

use vellum_kernel::listener::ClassifiedTrigger;

use crate::card::FaceAbility;
use crate::layout::Layout;
use crate::objects::room;
use crate::replacement::event::MatchedEvent;
use crate::state::{AbilityRef, TriggeredAbility};
use crate::table::GameTable;

/// Whether `e` is the event that the ability `of` triggers on. "This door" is the one with the
/// ability (see CR 709.5h), and "fully unlock" asks for both doors (see CR 709.5i).
pub(super) fn unlocked<L: Layout>(
    t: &GameTable,
    of: &AbilityRef<L, TriggeredAbility>,
    classified: ClassifiedTrigger,
    e: &MatchedEvent<L>,
) -> bool {
    let &MatchedEvent::DoorUnlocked { door, fully, .. } = e else {
        return false;
    };
    let ClassifiedTrigger::DoorUnlocked { fully: both } = classified else {
        return false;
    };
    if both {
        return fully;
    }
    let Some(FaceAbility::Own(index)) = of.ability.face_ability() else {
        return false;
    };
    room::door_of(t, of.card, of.face, index.index()) == Some(door)
}
