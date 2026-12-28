//! The checks of the conditions that ask what happened earlier in the turn.

use super::{Checked, Malformed, Scope, both};
use crate::ability::AbilityKind;
use crate::effect::{Amount, Condition, Objects};
use crate::filter::Filter;
use crate::trigger::{Subject, TriggerEvent};
use crate::{Governed, Players, Replaced};

/// Why a filter of a history question may not need a resolution: it is read as the thing
/// happens, when nothing is resolving for it.
const NEEDS_A_RESOLUTION: Malformed =
    Malformed::NotYet("an entry history filter that needs a resolution");

impl Scope<'_> {
    /// The checks of [`Condition::EnteredThisTurnUnder`], [`Condition::EnteredLastTurnUnder`],
    /// [`Condition::SacrificedThisTurn`], [`Condition::AttackedWithAtLeast`] and
    /// [`Condition::PutCounterOnThisTurn`].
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

    /// The checks of [`Condition::CastAnother`]. The object that asks remembers whether it was cast,
    /// and by whom, only while it is a spell or enters: a permanent may change controllers later.
    pub(super) const fn cast_another(self, filter: &Filter) -> Checked {
        let enters = match self.ability.replacement() {
            Some(replacement) => matches!(replacement.replaces, Replaced::ThisEnters),
            None => self.ability.triggers_as_this_enters(),
        };
        if !self.casting() && !enters && !matches!(self.ability.kind(), AbilityKind::Spell) {
            return Err(Malformed::NotYet(
                "Condition::CastAnother of an object that is neither a spell nor entering",
            ));
        }
        if filter.reads_source_power() {
            return Err(NEEDS_A_RESOLUTION);
        }
        self.history(&Players::You, filter)
    }

    /// The checks of [`Condition::AsCast`], which the table keeps for the ability of a spell
    /// ([`AbilityKind::Spell`]) and reads as the spell becomes cast, when nothing is resolving
    /// and no target is an instruction's yet. The intervening "if" of a permanent's own enters
    /// ability may ask it too, "if you cast it during your main phase".
    pub(super) const fn as_cast(self, condition: &Condition) -> Checked {
        if condition.needs_a_resolution() || condition.names_paid() || asks_paid_option(condition) {
            return Err(Malformed::NotYet(
                "Condition::AsCast of something only a resolving spell has",
            ));
        }
        if self.asks_as_it_enters() {
            return self.condition(condition);
        }
        both(self.remembers_its_casting(), self.condition(condition))
    }

    /// Whether the ability is "When this enters, if [what was so as it was cast], ..." or
    /// "This enters with ... if [what was so as it was cast]". An `Any` of `Paid` and `AsCast`
    /// branches is accepted too, keeping the paid branch outside the cast-time snapshot.
    const fn asks_as_it_enters(self) -> bool {
        let enters = match self.ability.trigger() {
            Some(trigger) => {
                matches!(trigger.event, TriggerEvent::Enters)
                    && matches!(trigger.subject, Subject::This)
            }
            None => match self.ability.replacement() {
                Some(replacement) => matches!(replacement.replaces, Replaced::ThisEnters),
                None => false,
            },
        };
        if !enters {
            return false;
        }
        match self.ability.condition() {
            Some(Condition::AsCast(_)) => true,
            Some(Condition::Any(parts)) => {
                let mut has_as_cast = false;
                let mut i = 0;
                while i < parts.len() {
                    if matches!(parts[i], Condition::AsCast(_)) {
                        has_as_cast = true;
                    } else if !matches!(parts[i], Condition::Paid(_)) {
                        return false;
                    }
                    i += 1;
                }
                has_as_cast
            }
            _ => false,
        }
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
        let is_spell_ability = matches!(self.ability.kind(), AbilityKind::Spell)
            || match self.ability.rule() {
                Some(rule) => matches!(rule.what, Governed::Counter(Objects::This)),
                None => false,
            };
        if !is_spell_ability {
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

/// Whether `condition` asks [`Condition::Paid`], which belongs outside [`Condition::AsCast`]
/// because a spell copy inherits paid costs without inheriting the cast-time snapshot (CR 707.10).
const fn asks_paid_option(condition: &Condition) -> bool {
    if matches!(condition, Condition::Paid(_)) {
        return true;
    }
    if let Condition::Not(inner) = condition {
        return asks_paid_option(inner);
    }
    if let Condition::Any(parts) | Condition::All(parts) = condition {
        let mut i = 0;
        while i < parts.len() {
            if asks_paid_option(&parts[i]) {
                return true;
            }
            i += 1;
        }
    }
    false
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
