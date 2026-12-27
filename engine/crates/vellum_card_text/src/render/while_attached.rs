//! The words of a permanent becoming attached ([`TriggerEvent::BecomesAttached`]) and of an effect
//! that lasts while it stays so ([`Duration::WhileAttachedToIt`]).

use super::Ctx;
use super::filters::Kind;
use super::words::duration_suffix;
use crate::continuous::Duration;
use crate::effect::Objects;
use crate::filter::Filter;
use crate::trigger::TriggerEvent;

/// "For as long as this Equipment remains attached to it", or of another attachment, which has
/// no name here, "for as long as that attachment is attached to it".
pub(super) fn kept_by(attachment: Objects, this: &str) -> String {
    if attachment == Objects::This {
        format!("for as long as {this} remains attached to it")
    } else {
        attached("that attachment")
    }
}

fn attached(what: &str) -> String {
    format!("for as long as {what} is attached to it")
}

impl Ctx {
    /// How long a resolving effect lasts, after what it does, as [`duration_suffix`] says it,
    /// with what became attached named: "for as long as that Aura is attached to it".
    pub(super) fn duration_after(&self, duration: Duration) -> String {
        match (duration, self.attached_noun()) {
            (Duration::WhileAttachedToIt(Objects::Carried), Some(noun)) => {
                format!(" {}", attached(noun))
            }
            _ => duration_suffix(duration, &self.this),
        }
    }

    /// "That Aura": what the trigger says became attached.
    pub(super) fn attached_noun(&self) -> Option<&'static str> {
        let trigger = (self.trigger)
            .filter(|trigger| matches!(trigger.event, TriggerEvent::BecomesAttached { .. }))?;
        Some(if self.names_equipment(trigger.subject) {
            "that Equipment"
        } else {
            "that Aura"
        })
    }

    /// "Becomes attached to a nonland permanent an opponent controls with mana value less than
    /// or equal to that Aura's mana value", or "enters attached to a creature".
    pub(super) fn becomes_attached(&mut self, event: TriggerEvent) -> String {
        let (verb, to, no_greater_mana_value) = match event {
            TriggerEvent::BecomesAttached {
                to,
                no_greater_mana_value,
            } => ("becomes", *to, no_greater_mana_value),
            TriggerEvent::EntersAttached(to) => ("enters", *to, false),
            _ => return String::new(),
        };
        let host = if let Filter::OneOf(host) = to {
            self.objects(*host)
        } else {
            self.noun(to, Kind::Permanent).indefinite(Kind::Permanent)
        };
        let limit = match self.attached_noun() {
            Some(noun) if no_greater_mana_value => {
                format!(" with mana value less than or equal to {noun}'s mana value")
            }
            _ => String::new(),
        };
        format!("{verb} attached to {host}{limit}")
    }
}
