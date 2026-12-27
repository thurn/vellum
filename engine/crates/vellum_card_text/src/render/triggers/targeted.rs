//! "Whenever you become the target of a spell or ability", alone or joined to a permanent's.

use super::super::Ctx;
use super::super::filters::Kind;
use crate::trigger::{Subject, Trigger, TriggerEvent};

impl Ctx {
    /// "Whenever you become the target of a spell or ability an opponent controls".
    pub(super) fn you_become_target(&mut self, trigger: &Trigger) -> String {
        let event = if trigger.event == TriggerEvent::YouBecomeTargetOfSpell {
            TriggerEvent::BecomesTargetOfSpell
        } else {
            TriggerEvent::BecomesTargetOfSpellOrAbility
        };
        let becomes = self.becomes_target(&Trigger { event, ..*trigger });
        let target = becomes.strip_prefix("becomes ").unwrap_or(&becomes);
        format!("whenever you become {target}")
    }

    /// "Whenever you and/or at least one permanent you control becomes the target of a spell
    /// or ability an opponent controls" ([`Trigger::or_you`]).
    pub(super) fn you_and_or_becomes_target(&mut self, trigger: &Trigger) -> Option<String> {
        let (true, Subject::A(filter)) = (trigger.or_you, trigger.subject) else {
            return None;
        };
        let noun = self.noun(filter, Kind::Permanent).singular(Kind::Permanent);
        let verb = self.becomes_target(trigger);
        Some(format!("whenever you and/or at least one {noun} {verb}"))
    }

    /// "Whenever you or another permanent you control becomes the target of a spell or ability an
    /// opponent controls": one ability with those two events, of the same players' spells and
    /// abilities.
    pub(in crate::render) fn you_or_a_permanent_becomes_target(
        &mut self,
        trigger: &Trigger,
    ) -> Option<String> {
        let mut events = trigger.events();
        let (first, second) = (events.next()?, events.next()?);
        if first.event != TriggerEvent::YouBecomeTargetOfSpellOrAbility
            || second.event != TriggerEvent::BecomesTargetOfSpellOrAbility
            || first.whose != second.whose
            || events.next().is_some()
        {
            return None;
        }
        let permanent = self.trigger_text(second);
        let permanent = permanent.strip_prefix("whenever ").unwrap_or(&permanent);
        Some(format!("whenever you or {permanent}"))
    }
}
