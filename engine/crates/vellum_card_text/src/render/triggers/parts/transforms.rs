//! What a trigger says after "transforms into".

use super::super::super::filters::Kind;
use super::super::Ctx;
use crate::Filter;
use crate::trigger::{Subject, Trigger, TriggerEvent};

/// A filter such as "a Phyrexian you control" or "a non-Human creature you control" split into
/// "you control" and what the permanent is, so that the latter is said after "transforms into".
/// Any other shape is returned whole.
pub(in super::super) fn transformed_into(filter: Filter) -> (Filter, Option<Filter>) {
    if let Filter::All(&[first, second]) = filter {
        match (first, second) {
            (rest @ Filter::Whose(_), into)
            | (into, rest @ Filter::Whose(_))
            | (rest, into @ Filter::SubtypeWord(_))
            | (into @ Filter::SubtypeWord(_), rest) => return (rest, Some(into)),
            _ => {}
        }
    }
    (filter, None)
}

/// What of `filter` is said before the verb of `event`: all but what "transforms into" says
/// after it ([`transformed_into`]).
pub(in super::super) fn named_before_the_verb(event: TriggerEvent, filter: Filter) -> Filter {
    if event == TriggerEvent::Transforms {
        transformed_into(filter).0
    } else {
        filter
    }
}

impl super::Ctx {
    /// "Transforms into [name]" or "enters or transforms into [name]", naming the face with the
    /// ability.
    pub(in crate::render) fn transforms_into(&self, event: TriggerEvent) -> String {
        let enters = if matches!(event, TriggerEvent::EntersOrTransformsInto) {
            "enters or "
        } else {
            ""
        };
        format!("{enters}transforms into {}", self.name)
    }
}

impl Ctx {
    /// "Transforms", or "transforms into a Phyrexian" where the trigger asks what the permanent
    /// is afterwards.
    pub(in super::super) fn transforms_verb(&mut self, trigger: &Trigger) -> String {
        if trigger.event == TriggerEvent::EntersTransformed {
            return "enters transformed".to_owned();
        }
        if trigger.event != TriggerEvent::Transforms || matches!(trigger.subject, Subject::This) {
            return self.transforms_into(trigger.event);
        }
        let Subject::A(filter) = trigger.subject else {
            return "transforms".to_owned();
        };
        match transformed_into(filter).1 {
            Some(into) => format!(
                "transforms into {}",
                self.noun(into, Kind::Permanent).indefinite(Kind::Permanent)
            ),
            None => "transforms".to_owned(),
        }
    }
}
