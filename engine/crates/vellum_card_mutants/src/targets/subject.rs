//! Neighbours of the filter in a trigger's subject.

use vellum_card::trigger::Subject;
use vellum_card::{Ability, Declared, Filter, Trigger, TriggerEvent};
use vellum_kernel::listener::listens_to;

use super::super::{Neighbours, abilities, at, leak, record, roles, what};
use super::{Scope, filters_matching};

/// `trigger` with one part of its subject's filter substituted at a time, keeping only
/// triggers that [`listens_to`] accepts in `ability`'s zones. Triggers that never test a
/// subject (`Miracle`, `Room`, `Reflexive`, replicate) produce no subject filter mutant.
pub(crate) fn subject_only_flips(
    trigger: &Trigger,
    ability: &Ability,
    node: &str,
    fixed_subject: bool,
    valid: &abilities::Placed,
) -> Neighbours<Trigger> {
    let (filter, wrap): (Filter, fn(Filter) -> Subject) = match trigger.subject {
        Subject::A(filter) => (filter, Subject::A),
        Subject::Another(filter) => (filter, Subject::Another),
        Subject::ThisOr(filter) => (filter, Subject::ThisOr),
        _ => return Vec::new(),
    };
    let subject_node = format!("{node}, trigger subject filter");
    if fixed_subject && matches!(trigger.subject, Subject::A(Filter::Any)) {
        record(
            &subject_node,
            || what("Filter", &filter),
            roles::Coverage::FixedSubject,
        );
        return Vec::new();
    }
    let tests_subject = !fixed_subject
        && !matches!(
            trigger.event,
            TriggerEvent::AttacksWith(declared)
                if !matches!(declared, Declared::ALONE | Declared::ALONE_AT_A_PLAYER)
        );
    let scope = Scope::for_trigger(trigger.event);
    let zones = ability.zones();
    let check = |f: Filter| {
        if !tests_subject {
            return false;
        }
        let changed = Trigger {
            subject: wrap(f),
            ..*trigger
        };
        listens_to(&changed, zones).is_ok() && valid(ability.with_trigger(leak(changed))).is_ok()
    };
    at(&subject_node, || filters_matching(filter, scope, &check))
        .into_iter()
        .map(|(name, filter)| {
            (
                name,
                Trigger {
                    subject: wrap(filter),
                    ..*trigger
                },
            )
        })
        .collect()
}
