//! What a definition may say of the first tap or the next spell of a turn.

use super::{Checked, Scope};
use crate::effect::{free_spells, storm_spells};
use crate::{
    Ability, Condition, Governed, KeywordEffect, Malformed, NextSpellEffect, Objects, TriggerEvent,
    When,
};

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
    /// "If a counter was put on this creature this turn": an object that has left the battlefield
    /// no longer says so, so only an ability's own condition asks it, of the ability's source.
    pub(super) const fn received_counter(self, objects: &Objects) -> Checked {
        if matches!(
            self.ability.condition(),
            Some(Condition::ReceivedCounterThisTurn(_))
        ) && matches!(objects, Objects::This)
        {
            self.objects(objects)
        } else {
            Err(Malformed::NotYet(
                "Condition::ReceivedCounterThisTurn other than as the whole `only_if` of an \
                 ability, of Objects::This",
            ))
        }
    }

    /// "Was dealt combat damage by this creature this turn": only the source of an ability keeps
    /// its last-known information for it, and a spell being cast has dealt none.
    pub(super) const fn dealt_by_this(self, players: &crate::Players) -> Checked {
        if self.casting() {
            return Err(Malformed::NotYet(
                "Condition::DealtCombatDamageByThis as a spell is cast",
            ));
        }
        super::both(self.players(players), self.objects(&Objects::This))
    }

    /// The check of an instruction about the next spell of some kind that a player casts, whose rule
    /// change says the kind, or `None` for any other instruction.
    pub(super) const fn next_spell(self, keyword: &KeywordEffect) -> Option<Checked> {
        let (spells, rule) =
            if let KeywordEffect::NextSpell(NextSpellEffect::NextSpellMayFlash(next)) = keyword {
                (next.spells(), next.flash)
            } else if let KeywordEffect::NextSpell(NextSpellEffect::NextSpellFree(_, free)) =
                keyword
            {
                (free_spells(free), *free)
            } else if let KeywordEffect::NextSpell(NextSpellEffect::NextSpellHasStorm(_, mark)) =
                keyword
            {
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
