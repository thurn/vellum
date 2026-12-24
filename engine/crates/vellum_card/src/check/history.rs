//! The checks of the conditions that ask what happened earlier in the turn.

use super::{Checked, Malformed, Scope};
use crate::Players;
use crate::filter::Filter;
use crate::trigger::TriggerEvent;

#[cfg(doc)]
use crate::effect::Condition;

/// Why a filter of a history question may not need a resolution: it is read as the thing
/// happens, when nothing is resolving for it.
const NEEDS_A_RESOLUTION: Malformed =
    Malformed::NotYet("an entry history filter that needs a resolution");

impl Scope<'_> {
    /// The checks of [`Condition::EnteredThisTurnUnder`] and [`Condition::SacrificedThisTurn`].
    pub(super) const fn history(self, players: &Players, filter: &Filter) -> Checked {
        if filter.needs_a_resolution() {
            return Err(NEEDS_A_RESOLUTION);
        }
        match self.filter(filter) {
            Ok(()) => self.players(players),
            Err(refused) => Err(refused),
        }
    }

    /// The checks of [`Condition::FirstCastThisTurn`], a fact about the spell a cast trigger
    /// triggered on, so only such an ability's trigger may read it.
    pub(super) const fn first_cast(self, filters: &[Filter]) -> Checked {
        let cast = match self.ability.trigger() {
            Some(trigger) => matches!(trigger.event, TriggerEvent::Casts),
            None => false,
        };
        if !cast || !self.ability.condition_at_trigger_only() {
            return Err(Malformed::TriggeredOn);
        }
        let mut i = 0;
        while i < filters.len() {
            if filters[i].needs_a_resolution() {
                return Err(NEEDS_A_RESOLUTION);
            }
            i += 1;
        }
        self.filters(filters)
    }
}
