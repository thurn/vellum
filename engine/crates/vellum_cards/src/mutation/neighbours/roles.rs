//! The player and subject of a trigger, and the combat roles a target filter names.

use vellum_card::{Ability, Filter, Players, Subject, Trigger, TriggerEvent, ZoneSet};
use vellum_kernel::listener::{Unmatched, listens_to};

use super::{Kind, Mutant, Neighbours, Site, leak, leak_slice, record, what};

/// The combat roles a filter can name.
const ROLES: [(Filter, &str); 4] = [
    (Filter::Attacking, "Filter::Attacking"),
    (Filter::Blocking, "Filter::Blocking"),
    (Filter::Blocked, "Filter::Blocked"),
    (Filter::Unblocked, "Filter::Unblocked"),
];

/// `filter` with one combat role in it replaced by another, for each role it names.
pub(super) fn role_swaps(filter: Filter) -> Neighbours<Filter> {
    match filter {
        Filter::Attacking | Filter::Blocking | Filter::Blocked | Filter::Unblocked => ROLES
            .iter()
            .filter(|(role, _)| *role != filter)
            .map(|&(role, name)| (format!("role {name}"), role))
            .collect(),
        Filter::Not(inner) => role_swaps(*inner)
            .into_iter()
            .map(|(name, inner)| (name, Filter::Not(leak(inner))))
            .collect(),
        Filter::All(parts) | Filter::AnyOf(parts) => {
            let mut out = Vec::new();
            for (i, &part) in parts.iter().enumerate() {
                for (name, changed) in role_swaps(part) {
                    let mut parts = parts.to_vec();
                    parts[i] = changed;
                    let parts = leak_slice(parts);
                    out.push((
                        name,
                        if matches!(filter, Filter::All(_)) {
                            Filter::All(parts)
                        } else {
                            Filter::AnyOf(parts)
                        },
                    ));
                }
            }
            out
        }
        _ => Vec::new(),
    }
}

/// `ability` with one combat role in the filter of its target `j` replaced by another.
pub(super) fn target_role_swaps(ability: &Ability, j: usize) -> Neighbours<Ability> {
    role_swaps(ability.targets()[j].filter)
        .into_iter()
        .map(|(name, filter)| {
            let mut specs = ability.targets().to_vec();
            specs[j].filter = filter;
            (name, ability.targeting(leak_slice(specs)))
        })
        .collect()
}

/// Trigger sites are recorded during the ability walk, before the listener and card checks
/// can reject a candidate. Count only the surviving changes to the named fields of this ability.
pub(super) enum Coverage {
    Count(usize),
    Trigger(Kind),
    UnusedPlayer,
}

impl From<usize> for Coverage {
    fn from(count: usize) -> Self {
        Self::Count(count)
    }
}

pub(super) fn count_triggers(sites: &mut [Site], valid: &[Mutant]) {
    for site in sites {
        if let Coverage::Trigger(kind) = site.found {
            let count = valid
                .iter()
                .filter(|m| m.kind == kind && m.node.starts_with(&site.node))
                .count();
            site.found = Coverage::Count(count);
        }
    }
}

/// Returns no player only for a placeholder. The listener rejects a change from "a player"
/// to "you" with `Unmatched::Whose` when this event has no player to match. This
/// accounts for the recipient of damage and for batched deaths and departures, whose
/// matcher in `look_back` reads the departing object's controller only for a batch.
pub(super) fn trigger_player(trigger: &Trigger, zones: ZoneSet) -> Option<Players> {
    use Players::{EachOpponent, EachPlayer, MostLife, You};
    use TriggerEvent as Event;

    if trigger.whose == EachPlayer {
        match trigger.event {
            // These fire directly. In particular, exploited matches the exploiting object
            // and records the controller of the exploit ability without testing whose.
            Event::Exploits
            | Event::Miracle
            | Event::Room(_)
            | Event::Reflexive
            | Event::DiesOrExiled => return None,
            // attack_trigger checks only MostLife, which a delayed listener cannot name.
            Event::Attacks => return (!trigger.delayed).then_some(MostLife),
            _ if listens_to(&trigger.whose(You), zones) == Err(Unmatched::Whose) => return None,
            _ => {}
        }
    }
    Some(match trigger.whose {
        EachOpponent => You,
        // In two-player combat the opponent normally receives damage from our attackers.
        EachPlayer
            if matches!(
                trigger.event,
                Event::DealsDamage { .. } | Event::CombatDamageBatch
            ) =>
        {
            You
        }
        You | EachPlayer => EachOpponent,
        _ => EachPlayer,
    })
}

/// Keep the walk's original type and variant even for an unused player. It accounts for
/// exactly one occurrence, leaving any identical player in the effect to its own sites.
pub(super) fn trigger_sites(at: &str, trigger: &Trigger, player: Option<Players>) {
    let node = format!("{at}, trigger");
    let event = Coverage::Trigger(Kind::TriggerEvent);
    record(&node, || what("TriggerEvent", &trigger.event), event);
    record(
        &node,
        || what("Subject", &trigger.subject),
        Coverage::Trigger(Kind::TriggerSubject),
    );
    record(
        &node,
        || what("Players", &trigger.whose),
        if player.is_some() {
            Coverage::Trigger(Kind::TriggerPlayer)
        } else {
            Coverage::UnusedPlayer
        },
    );
    if let Subject::A(filter) | Subject::Another(filter) | Subject::ThisOr(filter) = trigger.subject
    {
        // A change of subject need not change the filter inside it.
        record(
            &format!("{node} subject filter"),
            || what("Filter", &filter),
            Coverage::Trigger(Kind::TriggerSubject),
        );
    }
    if let TriggerEvent::State(condition) = trigger.event {
        record(
            &node,
            || what("Condition", condition),
            Coverage::Trigger(Kind::TriggerEvent),
        );
    }
}
