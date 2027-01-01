//! Neighbours of a triggered ability's trigger event, subject, duration and cast count.

use vellum_card::{Ability, Condition, Filter, Subject, Trigger, TriggerEvent, Types, ZoneSet};
use vellum_kernel::listener::{Unmatched, listens_to};

use super::Placed;
use super::events::{self, event_filter_flips, neighbour_event};
use crate::{Kind, leak, recording, roles, targets};

fn trigger_subject(trigger: &Trigger, ability: &Ability) -> Option<Subject> {
    // A reflexive trigger, a miracle and a room fire directly without testing a subject.
    // The replicate count belongs to its own spell, so the validator rejects another subject.
    if ability.is_replicate() || events::fixed_subject(trigger.event) {
        return None;
    }
    let accepts = |subject| {
        listens_to(
            &Trigger {
                subject,
                ..*trigger
            },
            ability.zones(),
        )
    };
    Some(match trigger.subject {
        // Only events about no object require the placeholder but reject a creature filter.
        // A player attacking, for example, still counts the attackers matching its filter.
        Subject::A(Filter::Any)
            if accepts(Subject::A(Filter::Types(Types::CREATURE))) == Err(Unmatched::Subject) =>
        {
            return None;
        }
        // A stack-only cast trigger with a paid-cost condition gets its source's
        // costs only when that source is the spell being cast. Matching any spell
        // would give the same result, so make the mutation exclude the source.
        Subject::This
            if trigger.event.is_cast()
                && ability.zones() == ZoneSet::STACK
                && matches!(ability.condition(), Some(Condition::Paid(_))) =>
        {
            Subject::Another(Filter::Any)
        }
        // A different creature exploiting something excludes the source even if it remains.
        Subject::This
            if matches!(
                trigger.event,
                TriggerEvent::Exploits | TriggerEvent::ExploitsMatching(_)
            ) =>
        {
            Subject::Another(Filter::Any)
        }
        // Attacks and blocks can refer to the creature the source is attached to.
        // A chapter, class level or becoming monstrous can refer only to the source.
        // An attack could be any creature's instead, but the attached creature is as near and
        // needs no second attacker to tell apart.
        Subject::This
            if accepts(Subject::A(Filter::Any)) == Err(Unmatched::Subject)
                || (trigger.event == TriggerEvent::Attacks && !trigger.delayed) =>
        {
            if accepts(Subject::AttachedTo).is_err() {
                return None;
            }
            Subject::AttachedTo
        }
        // From this permanent, or from an attacker of you, to every attacker.
        Subject::This | Subject::AttackingYouOrYourPlaneswalkers => Subject::A(Filter::Any),
        Subject::A(_) | Subject::AttachedTo => Subject::This,
        // A card is cycled from a hand, so it is never the permanent on the battlefield that
        // listens for "another card". Every game plays the same without "another". The card
        // check refuses "this card" there too, for the same reason, so what varies such a
        // subject is its filter ([`targets::subject_only_flips`]).
        Subject::Another(_)
            if trigger.event == TriggerEvent::Cycles && ability.zones() == ZoneSet::BATTLEFIELD =>
        {
            Subject::This
        }
        Subject::Another(filter) => Subject::A(filter),
        // "Whenever enchanted creature attacks", without "this creature or".
        Subject::ThisOr(_) if trigger.subject.is_this_or_host() => Subject::AttachedTo,
        // Without "or a creature it's paired with".
        Subject::ThisOr(_) if trigger.subject.is_this_or_partner() => Subject::This,
        // Without "this creature or", it no longer triggers on itself if it fails the filter.
        Subject::ThisOr(filter) => Subject::Another(filter),
        Subject::Carried(_) => return None,
    })
}

/// A delayed trigger with a stated duration lasting the other common duration instead.
fn duration(trigger: &Trigger) -> Option<(&'static str, Kind, String, Trigger)> {
    use vellum_card::Duration;
    let other = match trigger.until? {
        Duration::UntilYourNextTurn
        | Duration::UntilYourNextEndStep
        | Duration::UntilYourNextUpkeep
        | Duration::UntilNextEndStep
        | Duration::EndOfTheirNextTurn => Duration::EndOfTurn,
        Duration::EndOfTurn | Duration::Indefinite => Duration::UntilYourNextTurn,
        Duration::EndOfYourNextTurn
        | Duration::UntilTheirNextEndStep
        | Duration::UntilTheirNextTurn(_)
        | Duration::WhileMonarch(_)
        | Duration::DuringTheirNextTurn
        | Duration::UntilEndOfYourNextUpkeep
        | Duration::EndOfNextTurn
        | Duration::UntilTheirNextUntapStep(_)
        | Duration::ThroughNextCombat(_)
        | Duration::WhileControlled
        | Duration::WhileSameController
        | Duration::WhileAttached
        | Duration::EndOfCombat
        | Duration::ControllersNextCombat
        | Duration::ThatCombat
        | Duration::UntilAnotherExiledWithThis
        | Duration::UntilThisCardCastFromExile
        | Duration::WhileAffectedHas(_)
        | Duration::WhileAffectedTapped
        | Duration::WhileSourceTappedAnd(_)
        | Duration::WhileAffectedMatches(_)
        | Duration::WhileAttachedToIt(_)
        | vellum_card::Duration::WhileTapped(_)
        | Duration::UntilTurnedFaceDown
        | Duration::WhileAnyCarriedExiled
        | Duration::WhileFirstCarriedRemains
        | Duration::EndOfTurnOrRolled(_)
        | Duration::UntilPlayerCasts(_)
        | Duration::WhileTopOfLibrary
        | Duration::WhilePlayerHas(_)
        | Duration::WhileSource(_) => return None,
    };
    Some((
        "trigger duration",
        Kind::TriggerFrequency,
        format!("{other:?}"),
        trigger.until(other),
    ))
}

/// The counts of attackers next to a trigger's: one more, one fewer, and "exactly" for "at
/// least" or the other way round. "One or more" ([`vellum_card::Declared::ANY`]) has none, since
/// it is no count a card prints.
fn attackers_declared(trigger: &Trigger) -> Vec<(&'static str, Kind, String, Trigger)> {
    use vellum_card::Declared;
    if let TriggerEvent::AttacksWithAtLeast(n, filter) = trigger.event {
        // The text prints a number of 1 or more.
        return (n.checked_sub(1).filter(|&fewer| fewer > 0).into_iter())
            .chain([n + 1])
            .map(|n| {
                let event = TriggerEvent::AttacksWithAtLeast(n, filter);
                let changed = Trigger { event, ..*trigger };
                let name = format!("at least {n}");
                let field = "trigger attackers declared";
                (field, Kind::TriggerEvent, name, changed)
            })
            .collect();
    }
    let (declared, event): (Declared, fn(Declared) -> TriggerEvent) = match trigger.event {
        TriggerEvent::AttacksWith(declared) => (declared, TriggerEvent::AttacksWith),
        TriggerEvent::PlayerAttacks(declared) if declared != Declared::ANY => {
            (declared, TriggerEvent::PlayerAttacks)
        }
        _ => return Vec::new(),
    };
    let changed = |name: String, other: Declared| {
        let event = event(other);
        let changed = Trigger { event, ..*trigger };
        let field = "trigger attackers declared";
        (field, Kind::TriggerEvent, name, changed)
    };
    // "One or more creatures attack you" is no count either: any player's attack, instead.
    if declared == Declared::ANY.at_you()
        || declared == Declared::ANY.at_an_opponent()
        || declared.is_with_planeswalkers()
        || declared.is_at_your_planeswalkers()
        || declared.is_at_your_opponents()
        || declared.is_at_enchanted_player()
        || declared.is_between_you_and_enchanted()
        || declared.is_at_players()
    {
        let mut near = vec![changed("attack anyone".to_owned(), Declared::ANY)];
        if declared.per_planeswalker() {
            let once = Declared::ANY.at_your_planeswalkers();
            near.push(changed("once for all planeswalkers".to_owned(), once));
        }
        if declared.is_with_planeswalkers() {
            let alone = Declared::ANY.at_an_opponent();
            near.push(changed("opponents alone".to_owned(), alone));
        }
        return near;
    }
    // The nearest reading of "attacks a player alone" is "attacks alone".
    if declared == Declared::ALONE_AT_A_PLAYER {
        return vec![changed("attacks alone".to_owned(), Declared::ALONE)];
    }
    let n = declared.number();
    let build = |n: u8, exact: bool| {
        if exact {
            Declared::exactly(n)
        } else {
            Declared::at_least(n)
        }
    };
    let exact = declared.is_exact();
    let mut counts = vec![build(n, !exact)];
    if n < 31 {
        counts.push(build(n + 1, exact));
    }
    if n > 1 {
        counts.push(build(n - 1, exact));
    }
    counts
        .into_iter()
        .map(|other| changed(format!("{other:?}"), other))
        .collect()
}

/// A trigger about a card name, a creature type or a phase that the resolution making it chose or
/// added, without that limit.
fn chosen_value(trigger: &Trigger) -> Option<(&'static str, Kind, String, Trigger)> {
    let mut any = *trigger;
    let (field, name) = if trigger.chosen_name {
        any.chosen_name = false;
        ("trigger chosen name", "any name")
    } else if trigger.chosen_type {
        any.chosen_type = false;
        ("trigger chosen type", "any type")
    } else if trigger.that_phase {
        any.that_phase = false;
        ("trigger that phase", "the next such phase")
    } else if trigger.cancel_cost.is_some() {
        any.cancel_cost = None;
        ("trigger cancel cost", "never stopped")
    } else {
        return None;
    };
    Some((field, Kind::TriggerSubject, name.to_owned(), any))
}

pub(super) fn trigger_neighbours(
    ability: &Ability,
    at: &str,
    valid: &Placed,
    add: &mut impl FnMut(&str, Kind, String, Ability),
) {
    let trigger = ability.trigger().expect("triggered ability");
    let (event, fixed_event) =
        roles::event_change(ability, trigger, neighbour_event(trigger), valid);
    if let Some((name, changed)) = event {
        add("trigger event", Kind::TriggerEvent, name, changed);
    }
    let player = roles::trigger_player(trigger, ability.zones());
    let subject = roles::subject_change(ability, trigger, trigger_subject(trigger, ability), valid);
    let fixed_subject = subject.is_none() && !matches!(trigger.subject, Subject::Carried(_));
    if recording() {
        roles::trigger_sites(at, ability, player, fixed_subject, fixed_event);
    }
    let mut out = Vec::new();
    if let Some(whose) = player {
        out.push((
            "trigger player",
            Kind::TriggerPlayer,
            format!("Players::{whose:?}"),
            trigger.whose(whose),
        ));
    }
    if let Some(subject) = subject {
        out.push((
            "trigger subject",
            Kind::TriggerSubject,
            format!("{subject:?}"),
            Trigger {
                subject,
                ..*trigger
            },
        ));
    }
    for (name, changed) in targets::subject_only_flips(trigger, ability, at, fixed_subject, valid) {
        out.push((
            "trigger subject filter",
            Kind::TriggerSubject,
            name,
            changed,
        ));
    }
    for (name, changed) in event_filter_flips(trigger, at) {
        out.push(("trigger event filter", Kind::TriggerEvent, name, changed));
    }
    if trigger.batched {
        out.push((
            "trigger frequency",
            Kind::TriggerFrequency,
            "one per matching object".to_owned(),
            Trigger {
                batched: false,
                ..*trigger
            },
        ));
    }
    if let Some(number) = trigger.cast_number {
        use vellum_card::CastNumber;
        let other = match number {
            // "Your first Human creature spell" reads as "your first spell".
            CastNumber::InTurn(n)
            | CastNumber::ByCasterMatching(n)
            | CastNumber::ByCasterMatchingAtLeast(n)
            | CastNumber::ByCasterPaidFrom(n, _)
            | CastNumber::ByCasterAtLeast(n) => CastNumber::ByCaster(n),
            CastNumber::ByCaster(n) | CastNumber::InTurnMatching(n) => CastNumber::InTurn(n),
        };
        out.push((
            "cast number",
            Kind::TriggerFrequency,
            format!("{other:?}"),
            trigger.numbered(other),
        ));
    }
    out.extend(duration(trigger));
    out.extend(chosen_value(trigger));
    out.extend(attackers_declared(trigger));
    // Reveal and room abilities fire directly. They never register a listener to expire.
    if !trigger.delayed && !events::fires_directly(trigger.event) {
        out.push((
            "trigger frequency",
            Kind::TriggerFrequency,
            "next time".to_owned(),
            Trigger {
                delayed: true,
                ..*trigger
            },
        ));
    }
    for (field, kind, name, changed) in out {
        if listens_to(&changed, ability.zones()).is_ok() {
            add(field, kind, name, ability.with_trigger(leak(changed)));
        }
    }
}
