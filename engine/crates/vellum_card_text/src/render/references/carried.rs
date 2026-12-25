//! What a triggered ability carries, named by what it was: "it", "those tokens", "those
//! creatures".

use super::super::Ctx;
use crate::effect::Objects;
use crate::trigger::TriggerEvent;

impl Ctx {
    /// How a carried object is named once the carried tokens are known: "it", "them",
    /// "that creature" or "that card".
    pub(super) fn carried_reference(&self) -> String {
        if let Some(attached) = self.attached_noun() {
            return attached.to_owned();
        }
        if self.carried_cast_spell {
            return "that spell".to_owned();
        }
        if self.carries_entrants() || self.trigger.is_some_and(crate::Trigger::is_batched_exile) {
            return "them".to_owned();
        }
        // "Exile those tokens when this creature leaves the battlefield."
        let leaves = (self.trigger).is_some_and(|trigger| trigger.event == TriggerEvent::Leaves);
        match self.carried_tokens_plural {
            Some(false) if leaves => "that token",
            Some(true) if leaves => "those tokens",
            Some(false) if self.carried_the_tokens => "the token",
            Some(true) if self.carried_the_tokens => "the tokens",
            Some(false) => "it",
            Some(true) => "them",
            None if self.carries_attackers() => "those creatures",
            None if self.carried_exiled => "the exiled cards",
            None if self.carried_milled => "those creatures",
            // "Exile this creature. Return it", "Target creature gets +2/+2. Sacrifice it".
            None if matches!(
                self.carried_object(),
                Some(Objects::This | Objects::Target(_))
            ) =>
            {
                "it"
            }
            None if self.carried_noun() == "creature" => "that creature",
            None if self.carried_noun() == "artifact" => "that artifact",
            None => "that card",
        }
        .to_owned()
    }

    /// Whether the trigger is about a declaration of attackers, so that what it carries is
    /// those attackers: "whenever one or more creatures attack you, those creatures ...".
    pub(in super::super) fn carries_attackers(&self) -> bool {
        self.trigger
            .is_some_and(|trigger| matches!(trigger.event, TriggerEvent::PlayerAttacks(_)))
    }

    /// Whether the trigger is about permanents that entered together, so that what it carries is
    /// all of them: "whenever one or more tokens enter, for each of them, ...".
    pub(in crate::render) fn carries_entrants(&self) -> bool {
        self.trigger.is_some_and(crate::Trigger::is_batched_entry)
    }
}
