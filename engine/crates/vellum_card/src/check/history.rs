//! The checks of the conditions that ask what happened earlier in the turn.

use super::{Checked, Malformed, Scope, both};
use crate::Players;
use crate::ability::AbilityKind;
use crate::effect::{Amount, Condition, Objects};
use crate::filter::Filter;
use crate::trigger::{Subject, TriggerEvent};

/// Why a filter of a history question may not need a resolution: it is read as the thing
/// happens, when nothing is resolving for it.
const NEEDS_A_RESOLUTION: Malformed =
    Malformed::NotYet("an entry history filter that needs a resolution");

impl Scope<'_> {
    /// The checks of [`Condition::EnteredThisTurnUnder`], [`Condition::EnteredLastTurnUnder`] and
    /// [`Condition::SacrificedThisTurn`].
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

    /// The checks of [`Condition::AsCast`], which the table keeps for the ability of a spell
    /// ([`AbilityKind::Spell`]) and reads as the spell becomes cast, when nothing is resolving
    /// and no target is an instruction's yet. The intervening "if" of a permanent's own enters
    /// ability may ask it too, "if you cast it during your main phase".
    pub(super) const fn as_cast(self, condition: &Condition) -> Checked {
        if condition.needs_a_resolution() || condition.names_paid() {
            return Err(Malformed::NotYet(
                "Condition::AsCast of something only a resolving spell has",
            ));
        }
        if self.asks_as_it_enters() {
            return self.condition(condition);
        }
        both(self.remembers_its_casting(), self.condition(condition))
    }

    /// Whether the ability is "When this enters, if [what was so as it was cast], ...".
    const fn asks_as_it_enters(self) -> bool {
        let enters = match self.ability.trigger() {
            Some(trigger) => {
                matches!(trigger.event, TriggerEvent::Enters)
                    && matches!(trigger.subject, Subject::This)
            }
            None => false,
        };
        enters && matches!(self.ability.condition(), Some(Condition::AsCast(_)))
    }

    /// The checks of [`Amount::AsCast`], which are those of [`Condition::AsCast`].
    pub(super) const fn amount_as_cast(self, amount: &Amount) -> Checked {
        if amount.needs_a_resolution() || amount.names_paid() {
            return Err(Malformed::NotYet(
                "Amount::AsCast of something only a resolving spell has",
            ));
        }
        both(self.remembers_its_casting(), self.amount(amount))
    }

    /// Whether the ability is that of a spell, which remembers what its text asks "as you cast
    /// this spell".
    const fn remembers_its_casting(self) -> Checked {
        if !matches!(self.ability.kind(), AbilityKind::Spell) {
            return Err(Malformed::NotYet(
                "what was so \"as you cast this spell\" outside the ability of a spell",
            ));
        }
        // The text spliced onto another spell would ask it of that spell.
        let mut i = 0;
        while i < self.face.abilities.len() {
            if self.face.abilities[i].splice().is_some() {
                return Err(Malformed::NotYet(
                    "what was so \"as you cast this spell\" on a card with splice",
                ));
            }
            i += 1;
        }
        Ok(())
    }
}

/// Whether a [`crate::StackEffect::ChangeTargets`] is of "that spell", the one whose casting made
/// `ability` trigger, and changes one of its targets to an object, or lets the player choose new ones. Captured by
/// the Consulate, Perplexing Chimera.
pub(super) const fn changes_cast_spell(
    ability: &crate::Ability,
    of: &Objects,
    how: &crate::TargetChange,
) -> bool {
    let cast = match ability.trigger() {
        Some(trigger) => trigger.event.is_cast(),
        None => false,
    };
    cast && matches!(
        (of, how),
        (
            Objects::TriggeredOn,
            crate::TargetChange::ChangeOneTo(_) | crate::TargetChange::ChooseNew
        )
    )
}
