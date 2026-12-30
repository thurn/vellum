//! The words of an ability that watches one creature for a while.

use crate::{Ability, Duration, Subject, TriggerEvent};

/// "This turn, when target creature you control attacks and isn't blocked, ...": the clauses of
/// `delayed`, which watches the creature that the ability making it targets, with the target named
/// where the event happens to it. Whether `delayed` is such an ability.
pub(super) fn when_unblocked(delayed: &Ability, target: &str, clauses: &mut [String]) -> bool {
    let watches = delayed.trigger().is_some_and(|trigger| {
        trigger.event == TriggerEvent::AttacksAndIsntBlocked
            && matches!(trigger.subject, Subject::Carried(_))
            && trigger.until == Some(Duration::EndOfTurn)
    });
    if let Some(first) = clauses.first_mut().filter(|_| watches) {
        let said = first.replacen("that creature", target, 1);
        *first = format!("this turn, {}", super::words::uncapitalized(&said));
    }
    watches
}
