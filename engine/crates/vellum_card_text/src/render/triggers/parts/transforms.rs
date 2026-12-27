//! What a trigger says after "transforms into".

use crate::Filter;
use crate::trigger::TriggerEvent;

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
