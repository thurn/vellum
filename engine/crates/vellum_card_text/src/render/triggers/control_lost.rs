//! "When you lose control of this enchantment" ([`Trigger::LOSES_CONTROL`]).

use super::Ctx;
use crate::effect::Players;
use crate::trigger::{Subject, Trigger, TriggerEvent};

impl Ctx {
    /// The two events of [`Trigger::LOSES_CONTROL`] said as one: another player gains control of the
    /// permanent, or it leaves the battlefield.
    pub(super) fn loses_control(&mut self, trigger: &Trigger) -> Option<String> {
        let mut events = trigger.events();
        let (first, second) = (events.next()?, events.next()?);
        let control = matches!(
            (first.event, first.whose, second.event),
            (
                TriggerEvent::ControlChanges { from: Players::You },
                Players::EachPlayer,
                TriggerEvent::Leaves
            )
        );
        let this = matches!(
            (first.subject, second.subject),
            (Subject::This, Subject::This)
        );
        (control && this && events.next().is_none())
            .then(|| format!("when you lose control of {}", self.this))
    }
}
