//! How many times a trigger triggers on one event: once, or once for each occurrence the
//! event holds.
//!
//! Implements: none. The trigger module declares the rules of occurrences and additional times.

use super::draw;
use crate::card::{Subject, Trigger, TriggerEvent};
use crate::continuous::rule_change::makers;
use crate::filter::Evaluate;
use crate::layout::Layout;
use crate::replacement::event::{MatchedEvent, Recipient};
use crate::state::{AbilityRef, RuleKind, TriggeredAbility, Zone};
use crate::state::{ObjectRef, State};
use crate::table::GameTable;
use vellum_card::{DamageTaker, Governed, TriggerCause};
use vellum_kernel::stacks::{TokenMultiplicity as _, TriggerBatch as _};

/// How many times a trigger that fires on `e` triggers: for a draw event, as many as the cards it
/// matches ([`draw::times`]) ([CR 603.2c]): "An ability triggers only once each time its trigger
/// event occurs. However, it can trigger repeatedly if one event contains multiple occurrences."
///
/// [CR 603.2c]: https://yawgatog.com/resources/magic-rules/#R6032c
pub(super) fn times<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    trigger: &Trigger,
    e: &MatchedEvent<L>,
) -> u8 {
    match *e {
        MatchedEvent::Draw { player, cards } => draw::times(
            s,
            t,
            trigger,
            player,
            vellum_kernel::UnsignedNumber::to_u8_saturating(cards),
        ),
        // "Whenever a +1/+1 counter is put on": once for each counter, unless it says "one or
        // more".
        MatchedEvent::CountersPut { count, .. } if !trigger.batched => {
            vellum_kernel::UnsignedNumber::to_u8_saturating(count)
        }
        // A token stack's lifelink is a life gain event for each token (see CR 702.15e), and a
        // batched stack entry a copy for each copy it stands for.
        MatchedEvent::LifeGained { events: n, .. } | MatchedEvent::Copied { copies: n, .. } => {
            vellum_kernel::UnsignedNumber::to_u8_saturating(n)
        }
        MatchedEvent::Enters { .. }
        | MatchedEvent::Attack { .. }
        | MatchedEvent::Block { .. }
        | MatchedEvent::Damage { .. }
        | MatchedEvent::Step { .. }
        | MatchedEvent::Tokens { .. }
        | MatchedEvent::Cast { .. }
        | MatchedEvent::Played { .. }
        | MatchedEvent::Discard { .. }
        | MatchedEvent::DiscardBatch { .. }
        | MatchedEvent::PutIntoGraveyard { .. }
        | MatchedEvent::LeavesGraveyard { .. }
        | MatchedEvent::Targeted { .. }
        | MatchedEvent::Mutated { .. }
        | MatchedEvent::TurnedFaceUp { .. }
        | MatchedEvent::Transformed { .. }
        | MatchedEvent::ClassLevel { .. }
        | MatchedEvent::BecomesMonstrous { .. }
        | MatchedEvent::DesignationTaken { .. }
        | MatchedEvent::CombatDamageBatch { .. }
        | MatchedEvent::Blocked { .. }
        | MatchedEvent::Unblocked { .. }
        | MatchedEvent::CountersRemoved { .. }
        | MatchedEvent::DealtDamage { .. }
        | MatchedEvent::Tapped { .. }
        | MatchedEvent::Untapped { .. }
        | MatchedEvent::LifeLost { .. }
        | MatchedEvent::PlayerLost { .. }
        | MatchedEvent::CountersPut { .. }
        | MatchedEvent::Cycled { .. }
        | MatchedEvent::Crime { .. }
        | MatchedEvent::RingTempted { .. }
        | MatchedEvent::Acted { .. }
        | MatchedEvent::TappedForMana { .. }
        | MatchedEvent::ControlChanged { .. }
        | MatchedEvent::DealtTotal { .. } => 1,
    }
}

/// How many tokens the stack `object` is holds, or 1 for one object or one that has gone.
fn members<L: Layout>(s: &State<L>, object: ObjectRef<L>) -> u64 {
    if s.is_current(object) {
        s.multiplicity(object.slot)
    } else {
        1
    }
}

/// How many additional times the ability `of` triggers, of the permanent it is on ([CR 603.2d]): "An ability may state that a triggered ability triggers additional times. In this
/// case, rather than simply determining that such an ability has triggered, determine how many
/// times it should trigger, then that ability triggers that many times." Each permanent that
/// says so adds one. Its filter is read of the source, which is still where it was as an ability
/// that looks back in time is matched, so permanents that leave together count each other. One
/// test in a game with no such card. `entering` says that a permanent entering the battlefield
/// caused it, which some of them ask ([`TriggerCause::PermanentEntering`]).
///
/// [CR 603.2d]: https://yawgatog.com/resources/magic-rules/#R6032d
#[inline]
pub(super) fn additional<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    of: &AbilityRef<L, TriggeredAbility>,
    entering: bool,
) -> u64 {
    if t.rules_of(RuleKind::TriggersAgain).is_empty() {
        return 0;
    }
    said_to_trigger_again(s, t, of, entering)
}

#[cold]
#[inline(never)]
fn said_to_trigger_again<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    of: &AbilityRef<L, TriggeredAbility>,
    entering: bool,
) -> u64 {
    let Some(source) = of.source.filter(|&source| s.is_current(source)) else {
        return 0;
    };
    if s.object(source.slot).zone() != Zone::Battlefield {
        return 0;
    }
    let mut again = 0u64;
    for (maker, id, you) in makers(s, t, RuleKind::TriggersAgain) {
        let Governed::TriggersAgain { sources, cause } = t.rule(id).what else {
            unreachable!("a rule change of the kind that has abilities trigger again");
        };
        let caused = match cause {
            TriggerCause::Any => true,
            TriggerCause::PermanentEntering => entering,
        };
        if caused
            && of.controller.seat() == you
            && sources.matches(s, t, source.slot, you, &s.words_of(maker))
        {
            again = again.saturating_add(s.multiplicity(maker));
        }
    }
    again
}

/// Computes the trigger batch `(count, per_member)` for a trigger firing in a batch-capable
/// layout (`State<Large>`), scaling by source multiplicity `Ms` and event multiplicity `Me`
/// (see CR 603.2c). Returns `None` when the resulting count is zero.
#[allow(clippy::too_many_lines)] // One exhaustive match, an arm per event.
pub(super) fn batch<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    trigger: &Trigger,
    source: Option<ObjectRef<L>>,
    e: &MatchedEvent<L>,
) -> Option<L::Batch> {
    let base = u64::from(times(s, t, trigger, e));
    if base == 0 {
        return None;
    }
    let ms = source
        .filter(|&r| s.is_current(r))
        .map_or(1, |r| s.multiplicity(r.slot));
    let members = |object| members(s, object);
    let total = match *e {
        MatchedEvent::Enters {
            object,
            multiplicity,
            ..
        }
        | MatchedEvent::Discard {
            object,
            multiplicity,
        }
        | MatchedEvent::PutIntoGraveyard {
            object,
            multiplicity,
            ..
        }
        | MatchedEvent::LeavesGraveyard {
            object,
            multiplicity,
        } => pair_count(source, object, &trigger.subject, ms, multiplicity.get())
            .saturating_mul(base),
        MatchedEvent::Damage {
            source: dmg_source, ..
        }
        | MatchedEvent::DealtTotal {
            source: dmg_source, ..
        } => pair_count(
            source,
            dmg_source,
            &trigger.subject,
            ms,
            members(dmg_source),
        )
        .saturating_mul(base),
        // The object the trigger is about: the permanent dealt damage, or for a player dealt
        // damage, the source that dealt it. "Whenever you're dealt damage" counts the player
        // once for all the damage dealt at once, however many tokens a stack of sources holds.
        MatchedEvent::DealtDamage {
            source: dmg_source,
            to,
            ..
        } => {
            let object = match to {
                Recipient::Permanent(object) => object,
                Recipient::Player(_) => dmg_source,
            };
            let per_player = matches!(
                trigger.event,
                TriggerEvent::IsDealtDamage {
                    to: DamageTaker::Player,
                    ..
                }
            );
            let me = if per_player { 1 } else { members(object) };
            pair_count(source, object, &trigger.subject, ms, me).saturating_mul(base)
        }
        MatchedEvent::Block { blocker } => {
            pair_count(source, blocker, &trigger.subject, ms, members(blocker)).saturating_mul(base)
        }
        // Each token of a stack that changed control is a permanent of its own.
        MatchedEvent::ControlChanged { object, .. } => {
            pair_count(source, object, &trigger.subject, ms, members(object)).saturating_mul(base)
        }
        // One attacker of a declaration, matched against "whenever a creature you control
        // attacks" (`attack::fire_each`).
        MatchedEvent::Attack { attackers, .. }
            if super::attack::each_attacker(trigger)
                && let Some(attacker) = attackers.sole() =>
        {
            let object = s.object_ref(attacker);
            pair_count(source, object, &trigger.subject, ms, members(object)).saturating_mul(base)
        }
        MatchedEvent::Attack { .. }
        | MatchedEvent::Step { .. }
        | MatchedEvent::Tokens { .. }
        | MatchedEvent::Cast { .. }
        | MatchedEvent::Played { .. }
        | MatchedEvent::DiscardBatch { .. }
        | MatchedEvent::Draw { .. }
        | MatchedEvent::Targeted { .. }
        | MatchedEvent::Mutated { .. }
        | MatchedEvent::TurnedFaceUp { .. }
        | MatchedEvent::Transformed { .. }
        | MatchedEvent::ClassLevel { .. }
        | MatchedEvent::BecomesMonstrous { .. }
        | MatchedEvent::DesignationTaken { .. }
        | MatchedEvent::CombatDamageBatch { .. }
        | MatchedEvent::Blocked { .. }
        | MatchedEvent::Unblocked { .. }
        | MatchedEvent::CountersRemoved { .. }
        | MatchedEvent::Tapped { .. }
        | MatchedEvent::Untapped { .. }
        | MatchedEvent::LifeLost { .. }
        | MatchedEvent::PlayerLost { .. }
        | MatchedEvent::CountersPut { .. }
        | MatchedEvent::Cycled { .. }
        | MatchedEvent::Crime { .. }
        | MatchedEvent::RingTempted { .. }
        | MatchedEvent::Acted { .. }
        | MatchedEvent::TappedForMana { .. } => ms.saturating_mul(base),
        // Counted in full, which `times` would cut at 255: one trigger for each event, in one
        // batch however many copies a storm or "copy it N times" made.
        MatchedEvent::LifeGained { events: n, .. } | MatchedEvent::Copied { copies: n, .. } => {
            ms.saturating_mul(n.into())
        }
    };
    L::Batch::of(total, ms > 1)
}

/// Cuts `batch`, the batch of an ability that "triggers only once each turn", to one
/// occurrence for each member of its source's stack: an event with several occurrences (three
/// counters put at once) triggers each permanent's ability once.
pub(super) fn once_each_turn<L: Layout>(
    s: &State<L>,
    source: Option<ObjectRef<L>>,
    batch: L::Batch,
) -> L::Batch {
    let ms = source
        .filter(|&r| s.is_current(r))
        .map_or(1, |r| s.multiplicity(r.slot));
    if batch.count() <= ms {
        return batch;
    }
    L::Batch::of(ms, batch.per_member()).unwrap_or(batch)
}

/// Computes the trigger batch `(count, per_member)` for a leaves-the-battlefield look-back
/// trigger in a batch-capable layout (see CR 603.10a).
pub(super) fn look_back_batch<L: Layout>(
    s: &State<L>,
    subject: &Subject,
    source: Option<ObjectRef<L>>,
    left: ObjectRef<L>,
) -> Option<L::Batch> {
    let ms = source
        .filter(|&r| s.is_current(r))
        .map_or(1, |r| s.multiplicity(r.slot));
    let me = if s.is_current(left) {
        s.multiplicity(left.slot)
    } else {
        1
    };
    let total = pair_count(source, left, subject, ms, me);
    L::Batch::of(total, ms > 1)
}

/// Total trigger instances when `ms` identical source permanents observe `me` identical event
/// objects: self-triggers (`Subject::This`) fire once per member (`ms`), self-observing
/// "another" triggers fire `ms * (ms - 1)`, and distinct-slot pairs fire `ms * me`.
#[inline]
fn pair_count<L: Layout>(
    source: Option<ObjectRef<L>>,
    event_object: ObjectRef<L>,
    subject: &Subject,
    ms: u64,
    me: u64,
) -> u64 {
    if source.is_some_and(|src| src.slot == event_object.slot) {
        match subject {
            Subject::This => ms,
            Subject::Carried(_) => 0,
            Subject::Another(_) => ms.saturating_mul(ms.saturating_sub(1)),
            // Each member is "this" to itself and "another" to the rest.
            Subject::A(_)
            | Subject::ThisOr(_)
            | Subject::AttachedTo
            | Subject::AttackingYouOrYourPlaneswalkers => ms.saturating_mul(me),
        }
    } else {
        ms.saturating_mul(me)
    }
}
