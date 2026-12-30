//! Triggers for a permanent destroyed by an opponent's spell or ability, and state triggers
//! watching a matching permanent.

use super::{Subject, Trigger, TriggerEvent};
use crate::effect::Condition;
use crate::filter::Filter;

impl Trigger {
    /// "Whenever [subject] is destroyed" ([`TriggerEvent::Destroyed`]).
    pub const fn destroyed(subject: Subject) -> Trigger {
        Trigger::of(TriggerEvent::Destroyed, subject)
    }

    /// "Whenever [filter] is destroyed by a spell or ability an opponent controls."
    pub const fn destroyed_by_opponent_spell_or_ability(filter: Filter) -> Trigger {
        Trigger::of(
            TriggerEvent::DestroyedByOpponentSpellOrAbility,
            Subject::A(filter),
        )
    }

    /// "When [filter] [condition]", a per-permanent state trigger (CR 603.8).
    pub const fn permanent_state(
        filter: &'static Filter,
        condition: &'static Condition,
    ) -> Trigger {
        Trigger::of(
            TriggerEvent::PermanentState { filter, condition },
            Subject::A(Filter::Any),
        )
    }
}
