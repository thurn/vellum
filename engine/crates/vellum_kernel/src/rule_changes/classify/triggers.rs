//! Which kinds of rule change say that triggered abilities trigger again, or that an event does not
//! cause them to trigger.
//!
//! Implements: none. Classifies rule changes described by card definitions.

use vellum_card::{Governed, TriggerSources};

use super::super::{RuleKind, Unchecked, of_a_permanent, of_a_permanent_or_the_chosen_type};

/// The kind of `what`, whose filters are of permanents, read for the controller of the one that
/// says it.
pub(super) fn kind(what: Governed) -> Result<RuleKind, Unchecked> {
    let (read, kind) = if let Governed::TriggersAgain { sources, cause, .. } = what {
        // "If a triggered ability of an Ally you control triggers, ...". "Another creature you
        // control of the chosen type": the type that the permanent that says it chose.
        let sources_read = if let TriggerSources::Permanents(filter) = sources {
            of_a_permanent_or_the_chosen_type(filter)
        } else {
            (sources.filter()).is_none_or(|&filter| of_a_permanent(filter))
        };
        let cause_read = (cause.filter()).is_none_or(|&filter| of_a_permanent(filter));
        (sources_read && cause_read, RuleKind::TriggersAgain)
    } else if let Governed::EnteringCausesNoTriggers(filter) = what {
        // "Artifacts and creatures entering don't cause abilities to trigger.": of a permanent
        // that entered.
        (of_a_permanent(filter), RuleKind::EnteringCausesNoTriggers)
    } else if let Governed::DyingCausesNoTriggers(filter) = what {
        (of_a_permanent(filter), RuleKind::DyingCausesNoTriggers)
    } else if let Governed::EnteringCausesNoTriggersOf { entering, sources } = what {
        // "Permanents entering don't cause abilities of permanents your opponents control to
        // trigger.": of what entered and of the permanent with the triggered ability.
        let read = of_a_permanent(entering) && of_a_permanent(sources);
        (read, RuleKind::EnteringCausesNoTriggersOf)
    } else {
        return Err(Unchecked::Rule);
    };
    read.then_some(kind).ok_or(Unchecked::Filter)
}
