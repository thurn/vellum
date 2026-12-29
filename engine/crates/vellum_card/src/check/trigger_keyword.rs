//! Keyword-effect checks tied to delayed triggers.

use crate::continuous::Duration;
use crate::trigger::{Subject, TriggerEvent};

use super::{Checked, Malformed};

impl super::Scope<'_> {
    /// A repeated damage watch is a delay with a stated duration and one carried subject.
    pub(super) const fn check_keyword(self, keyword: &crate::KeywordEffect) -> Checked {
        if let Some(checked) = self.next_spell(keyword) {
            return checked;
        }
        if let crate::KeywordEffect::DelayForCountersPut(index) = keyword {
            if !follows_a_distribution(self.ability) {
                return Err(Malformed::NotYet(
                    "a delay for each counter put, right after anything but a distribution among targets",
                ));
            }
            return self.instruction(&crate::prelude::delay_carrying_with(
                *index,
                crate::Amount::Fixed(1),
                crate::Objects::Those,
            ));
        }
        let crate::KeywordEffect::RepeatDamageWatch(objects, index) = keyword else {
            return keyword.check();
        };
        let at = *index as usize;
        if at >= self.face.abilities.len()
            || !matches!(self.face.abilities[at].trigger(),
            Some(trigger) if matches!(trigger.until, Some(Duration::EndOfTurn))
                && matches!(trigger.subject, Subject::Carried(_))
                && matches!(trigger.event, TriggerEvent::IsDealtDamage { to: crate::DamageTaker::Permanent, .. }))
        {
            return Err(Malformed::NotYet(
                "a damage watch needs a delayed trigger on damage to the carried permanent this turn",
            ));
        }
        self.instruction(&crate::prelude::delay_with(*index, *objects))
    }
}

/// Whether each [`crate::KeywordEffect::DelayForCountersPut`] of `ability` comes right after the
/// instruction of its sequence that distributes counters among targets.
const fn follows_a_distribution(ability: &crate::Ability) -> bool {
    let crate::Behavior::Data(crate::Effect::Sequence(parts)) = ability.body() else {
        return false;
    };
    let mut distributed = false;
    let mut i = 0;
    while i < parts.len() {
        if matches!(
            parts[i],
            crate::Effect::Keyword(crate::KeywordEffect::DelayForCountersPut(_))
        ) && !distributed
        {
            return false;
        }
        distributed = matches!(
            parts[i],
            crate::Effect::AddCounters {
                count: crate::Amount::Divided { .. },
                ..
            }
        );
        i += 1;
    }
    true
}
