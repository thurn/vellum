//! The player and subject of a trigger, and the combat roles a target filter names.

use super::abilities::Placed;
use vellum_card::{
    Ability, Act, Acts, Dealing, Filter, Malformed, ManaEvent, Players, Subject, Trigger,
    TriggerEvent, Zone, ZoneSet,
};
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

/// `filter`, which names creatures attacking `who`, with other players that `valid` accepts, or
/// attacking anyone or anything. One that counts planeswalkers too
/// ([`Filter::AttackingPlayerOrPlaneswalkers`]) is also tried without them.
pub(super) fn attacked_swaps(
    filter: Filter,
    who: Players,
    valid: &dyn Fn(Filter) -> bool,
) -> Neighbours<Filter> {
    let walkers = matches!(filter, Filter::AttackingPlayerOrPlaneswalkers(_));
    let of = |players: Players| {
        if walkers {
            Filter::AttackingPlayerOrPlaneswalkers(leak(players))
        } else {
            Filter::AttackingPlayer(leak(players))
        }
    };
    let mut out: Neighbours<Filter> =
        super::operands::chooser_matching(who, &|players| valid(of(players)))
            .into_iter()
            .map(|(name, players)| (name, of(players)))
            .collect();
    if walkers {
        let alone = Filter::AttackingPlayer(leak(who));
        out.push(("filter attacking the player".to_owned(), alone));
    }
    out.push(("filter attacking anyone".to_owned(), Filter::Attacking));
    out
}

/// Trigger sites are recorded before the listener and card
/// checks can reject a candidate. Count only the surviving changes to these sites.
pub(super) enum Coverage {
    Count(usize),
    Trigger(Kind),
    UnusedPlayer,
    /// A subject the trigger does not test or the listener requires, including its placeholder filter.
    FixedSubject,
    /// A linked instruction or keyword requires this occurrence of the event.
    FixedEvent,
    /// A player fixed by a mana ability or instruction with no legal two-player neighbour.
    FixedPlayer,
    /// An object reference fixed by a rule or repeat-reveal loop with no legal neighbour.
    FixedObject,
    /// The reveal of a card in a hand, which activating its ability does without that cost.
    RevealedAnyway,
    /// A counter kind fixed by a keyword or rewrite variant that has no `CounterKind` field.
    FixedCounter,
}

impl From<usize> for Coverage {
    fn from(count: usize) -> Self {
        Self::Count(count)
    }
}

pub(super) fn count_survivors(sites: &mut [Site], valid: &[Mutant]) {
    for site in sites {
        let count = match site.found {
            Coverage::Trigger(kind) => valid
                .iter()
                .filter(|m| m.kind == kind && m.node.starts_with(&site.node))
                .count(),
            Coverage::Count(_)
            | Coverage::UnusedPlayer
            | Coverage::FixedEvent
            | Coverage::FixedSubject
            | Coverage::FixedPlayer
            | Coverage::FixedObject
            | Coverage::RevealedAnyway
            | Coverage::FixedCounter => continue,
        };
        site.found = Coverage::Count(count);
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
            | Event::ExploitsMatching(_)
            | Event::PlaysExiledWithThis
            | Event::PlaysThisWay
            | Event::Miracle
            | Event::RevealFirstDraw
            | Event::RevealFirstDrawOnYourTurn
            | Event::RevealFirstDrawEachTurn
            | Event::Room(_)
            | Event::Reflexive => return None,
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
                Event::DealsDamage { .. }
                    | Event::CombatDamageBatch
                    | Event::CombatDamageBatchOrBattle
            ) =>
        {
            You
        }
        You | EachPlayer => EachOpponent,
        _ => EachPlayer,
    })
}

/// Changing an event can also change where it is heard or whether it comes in batches.
/// Check the listener with those settings. The final card check counts surviving changes.
pub(super) fn event_change(
    ability: &Ability,
    trigger: &Trigger,
    candidate: Option<TriggerEvent>,
    valid: &Placed,
) -> (Option<(String, Ability)>, bool) {
    use vellum_card::{Amount, Comparison, Condition, Objects};

    // Only Attacks records how many players were attacked or tests for the player
    // with the most life. Narrow the event to attacks alongside another creature.
    if trigger.event == TriggerEvent::Attacks
        && (ability.is_melee() || trigger.whose == Players::MostLife)
        && ability.condition().is_none()
    {
        const TOGETHER: Condition = Condition::Compare(
            Amount::Count(&Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::Attacking,
            }),
            Comparison::AtLeast,
            Amount::Fixed(2),
        );
        return (
            Some((
                "attack with another creature".to_owned(),
                ability.triggers_while(&TOGETHER),
            )),
            false,
        );
    }
    let (event, fixed) = alternative_event(ability, trigger, candidate, valid);
    let changed = event.and_then(|event| {
        let mut other = Trigger { event, ..*trigger };
        // Life gain carries the amount in a single event, as a discard batch does.
        if trigger.event.is_discard() && trigger.batched {
            other.batched = false;
        }
        let mut changed = ability.with_trigger(leak(other));
        // The reveal fires directly in hand. Graveyard arrivals listen in the new zone.
        if trigger.event == TriggerEvent::Miracle {
            changed = changed.in_zones(ZoneSet::GRAVEYARD);
        }
        listens_to(&other, changed.zones()).ok()?;
        Some((format!("{event:?}"), changed))
    });
    (changed, fixed)
}

/// If the normal event loses information the listener or effect reads, try one that
/// retains it. Only a constraint that requires the original event fixes the site.
/// All alternatives still go through the listener and whole-card checks.
fn alternative_event(
    ability: &Ability,
    trigger: &Trigger,
    candidate: Option<TriggerEvent>,
    valid: &Placed,
) -> (Option<TriggerEvent>, bool) {
    use TriggerEvent as Event;
    let Some(event) = candidate else {
        return (None, false);
    };
    // Enlist queues its bonus directly when the creature taps. The delayed
    // ability never waits for an event, so even a different event cannot
    // change when the bonus triggers.
    if trigger.event == Event::Reflexive && ability.is_enlist() {
        return (None, true);
    }
    // Only Casts can carry an ordinal. The ordinal has its own neighbours.
    if trigger.cast_number.is_some() {
        return (None, true);
    }
    // Only rebuild the definition early when the rejection could identify a
    // fixed field or select a different event. The final check sees every mutant.
    if !matches!(
        trigger.event,
        Event::Casts
            | Event::Attacks
            | Event::GainsLife
            | Event::Sacrifices
            | Event::Mana(ManaEvent::TappedForMana)
            | Event::Acts(_)
            | Event::BecomesBlocked { .. }
            | Event::DealsDamage { .. }
            | Event::LastCounterRemoved(_)
            | Event::BecomesTargetOfSpellOrAbility
            | Event::Reflexive
    ) && !ability.is_unearth_exile()
    {
        return (Some(event), false);
    }
    let changed = Trigger { event, ..*trigger };
    match valid(ability.with_trigger(leak(changed))) {
        Ok(()) if listens_to(&changed, ability.zones()).is_ok() => return (Some(event), false),
        // Storm and replicate count spells or payments on this cast. Flanking needs
        // its matching keyword bit. Ward and suspend each require their own event.
        Err(
            Malformed::CastBefore
            | Malformed::Flanking
            | Malformed::FlankingGrant
            | Malformed::WardCost
            | Malformed::Suspend,
        ) => return (None, true),
        // A reflexive instruction or exert names a reflexive ability. Unearth
        // likewise names its own exile ability. An ordinary delay breaks either link.
        Err(Malformed::Delayed)
            if ability.is_unearth_exile() || trigger.event == Event::Reflexive =>
        {
            return (None, true);
        }
        _ => {}
    }
    let fallback = match trigger.event {
        // Both life changes carry the amount and can be limited to the first this turn.
        Event::GainsLife => Event::LosesLife,
        Event::Attacks => Event::BecomesBlocked { by: None },
        // A cast alone can test the targets or mana value of the spell.
        Event::Casts => Event::CastsFrom(Zone::Graveyard),
        // Both name the permanent and the player who acted on it.
        Event::Sacrifices => Event::Mana(ManaEvent::TappedForMana),
        Event::Mana(ManaEvent::TappedForMana) => Event::Sacrifices,
        // A crewing creature can saddle a Mount instead.
        Event::Acts(acts) if acts.has(Act::Crews) => Event::Acts(Acts::of(Act::Saddles)),
        // Exploring a land card for exploring any card or a nonland card, and the reverse.
        Event::Acts(acts) if acts.has(Act::ExploresNonland) => {
            Event::Acts(Acts::of(Act::ExploresLand))
        }
        Event::Acts(acts) if acts.has(Act::ExploresLand) => {
            Event::Acts(Acts::of(Act::ExploresNonland))
        }
        // Preserve the defending player, the recipient or the amount dealt.
        Event::BecomesBlocked { by: None } => Event::Attacks,
        Event::DealsDamage {
            dealing,
            to,
            at_least,
            exactly_toughness,
        } => Event::DealsDamage {
            at_least,
            exactly_toughness,
            dealing: if dealing == Dealing::Combat {
                Dealing::Noncombat
            } else {
                Dealing::Combat
            },
            to,
        },
        _ => return (None, false),
    };
    (Some(fallback), false)
}

/// A delayed departure can watch only its own source. A defending player or a
/// declaration of multiple attackers can also be relative to an attached creature.
pub(super) fn subject_change(
    ability: &Ability,
    trigger: &Trigger,
    candidate: Option<Subject>,
    valid: &Placed,
) -> Option<Subject> {
    let subject = candidate?;
    if !matches!(trigger.subject, Subject::This) {
        return Some(subject);
    }
    if trigger.delayed && trigger.event == TriggerEvent::Leaves {
        return None;
    }
    match valid(ability.with_trigger(leak(Trigger {
        subject,
        ..*trigger
    }))) {
        // Spell counts, the flanking bit and the first occurrence of a source's
        // event require this exact subject.
        Err(
            Malformed::CastBefore
            | Malformed::Flanking
            | Malformed::FlankingGrant
            | Malformed::FirstTime,
        ) => None,
        Err(Malformed::DefendingPlayer | Malformed::AttacksWithFilter) => Some(Subject::AttachedTo),
        _ => Some(subject),
    }
}

/// Keep the walk's original type and variant even for a placeholder. Each site accounts
/// for one occurrence, leaving identical players and filters in the effect to their own sites.
pub(super) fn trigger_sites(
    at: &str,
    ability: &Ability,
    player: Option<Players>,
    fixed_subject: bool,
    fixed_event: bool,
) {
    let trigger = ability.trigger().expect("triggered ability");
    let node = format!("{at}, trigger");
    let event = if fixed_event {
        Coverage::FixedEvent
    } else {
        Coverage::Trigger(Kind::TriggerEvent)
    };
    record(&node, || what("TriggerEvent", &trigger.event), event);
    record(
        &node,
        || what("Subject", &trigger.subject),
        if fixed_subject {
            Coverage::FixedSubject
        } else {
            Coverage::Trigger(Kind::TriggerSubject)
        },
    );
    record(
        &node,
        || what("Players", &trigger.whose),
        // Changing whose end step triggers the exile replaces the keyword
        // ability. Unearth requires that exact ability at the linked index.
        if ability.is_unearth_exile() {
            Coverage::FixedPlayer
        } else if player.is_some() {
            Coverage::Trigger(Kind::TriggerPlayer)
        } else {
            Coverage::UnusedPlayer
        },
    );
    if let TriggerEvent::State(condition) | TriggerEvent::PermanentState { condition, .. } =
        trigger.event
    {
        record(
            &node,
            || what("Condition", condition),
            Coverage::Trigger(Kind::TriggerEvent),
        );
    }
}
