//! The subtype a trigger says after "transforms into".

use crate::trigger::TriggerEvent;

/// A filter such as "a Phyrexian you control" split into "you control" and the subtype, so
/// that the subtype is said after "transforms into". Any other shape is returned whole.
pub(in super::super) fn transformed_into(
    filter: crate::Filter,
) -> (crate::Filter, Option<crate::Subtype>) {
    if let crate::Filter::All(&[first, second]) = filter {
        match (first, second) {
            (rest, crate::Filter::SubtypeWord(word)) | (crate::Filter::SubtypeWord(word), rest) => {
                return (rest, Some(word.printed()));
            }
            _ => {}
        }
    }
    (filter, None)
}

/// What of `filter` is said before the verb of `event`: all but the subtype that "transforms
/// into" says after it ([`transformed_into`]).
pub(in super::super) fn named_before_the_verb(
    event: TriggerEvent,
    filter: crate::Filter,
) -> crate::Filter {
    if event == TriggerEvent::Transforms {
        transformed_into(filter).0
    } else {
        filter
    }
}
