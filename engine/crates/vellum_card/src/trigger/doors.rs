//! The triggers on a door of a Room becoming unlocked. The rooms of a dungeon are
//! [`super::Room`].

use super::{Subject, Trigger, TriggerEvent};
use crate::effect::Players;
use crate::filter::Filter;

impl Trigger {
    /// "When you unlock this door" ([`TriggerEvent::UnlocksDoor`]), of the half of a Room that
    /// has the ability.
    pub const UNLOCKS_THIS_DOOR: Trigger =
        Trigger::of(TriggerEvent::UnlocksDoor, Subject::This).whose(Players::You);

    /// "Whenever [whose] fully unlock a Room" ([`TriggerEvent::FullyUnlocksRoom`]). Eerie is this
    /// and an enchantment entering, as one ability with two events ([`Trigger::also`]).
    pub const fn fully_unlocks_room(whose: Players) -> Trigger {
        Trigger::of(TriggerEvent::FullyUnlocksRoom, Subject::A(Filter::Any)).whose(whose)
    }
}
