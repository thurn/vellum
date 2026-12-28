//! What a definition may say of the first tap or the next spell of a turn.

use super::{Checked, Scope};
use crate::effect::{free_spells, storm_spells};
use crate::{Ability, Condition, Governed, KeywordEffect, Malformed, Objects, TriggerEvent, When};

/// "If it's the first time that creature has become tapped this turn" is about the tap that made the
/// ability trigger: it is the whole intervening "if" of a trigger about each permanent that becomes
/// tapped, beside whose turn it is, and names that permanent.
pub(super) const fn first_tap(ability: &Ability, objects: &Objects) -> Checked {
    let whole = match ability.condition() {
        // "Becomes tapped during your turn, if ...": the turn is part of the trigger event.
        Some(Condition::All([Condition::TurnOf(_), rest])) => {
            ability.condition_at_trigger_only() && rest.settled_by_event()
        }
        Some(condition) => condition.settled_by_event(),
        None => false,
    };
    let taps = match ability.trigger() {
        Some(trigger) => matches!(trigger.event, TriggerEvent::BecomesTapped) && !trigger.batched,
        None => false,
    };
    if whole && taps && matches!(objects, Objects::TriggeredOn) {
        Ok(())
    } else {
        Err(Malformed::FirstTap)
    }
}

impl Scope<'_> {
    /// The check of an instruction about the next spell of some kind that a player casts, whose rule
    /// change says the kind, or `None` for any other instruction.
    pub(super) const fn next_spell(self, keyword: &KeywordEffect) -> Option<Checked> {
        let (spells, rule) = if let KeywordEffect::NextSpellMayFlash(next) = keyword {
            (next.spells(), next.flash)
        } else if let KeywordEffect::NextSpellFree(_, free) = keyword {
            (free_spells(free), *free)
        } else if let KeywordEffect::NextSpellHasStorm(_, mark) = keyword {
            (storm_spells(mark), *mark)
        } else {
            return None;
        };
        let Some(spells) = spells else {
            return Some(Err(Malformed::Rules));
        };
        // A mark that permits nothing names the spells alone.
        Some(
            if matches!(rule.what, Governed::CastSpells(_)) && matches!(rule.when, When::AsUsual) {
                self.filter(spells)
            } else {
                self.rule(rule)
            },
        )
    }
}
