//! Counters put on a permanent ([`EventKind::CountersPut`]): matching one placement, and the
//! "one or more" form, which an instruction that puts counters of several kinds on a permanent
//! triggers only once for that permanent.
//!
//! Implements: none. The trigger module declares the rules of trigger events (CR 603.2).

use super::subject::MatchSubject;
use super::{fire_through, fires, visit_kind, zone_batch};
use crate::card::{Ability, Trigger, TriggerEvent, Words};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Number as _};
use crate::replacement::event::{Event, EventKind, MatchedEvent};
use crate::state::{CounterKind, ObjectRef, PendingTrigger, State, TriggerInfo};
use crate::table::GameTable;

/// One placement of counters: the permanent, the kind, how many were put and who put them
/// (`None` for the permanent's controller).
pub(crate) type Placement<L> = (
    ObjectRef<L>,
    CounterKind,
    <L as Layout>::Count,
    Option<Seat>,
);

/// Whether the trigger is about all the permanents given counters at once, "on one or more
/// creatures", and not about each of them.
pub(super) const fn on_any(trigger: &Trigger) -> bool {
    matches!(trigger.event, TriggerEvent::CountersPutOnAny(_))
}

/// How many times a counter-put or counter-removed trigger fires for `count` counters: once for
/// each counter, unless the trigger is batched ("one or more") or waits for the last counter
/// (see [CR 603.2c]).
///
/// [CR 603.2c]: https://yawgatog.com/resources/magic-rules/#R6032c
pub(super) fn times<L: Layout>(trigger: &Trigger, count: L::Count) -> u8 {
    if trigger.batched || matches!(trigger.event, TriggerEvent::LastCounterRemoved(_)) {
        1
    } else {
        vellum_kernel::UnsignedNumber::to_u8_saturating(count)
    }
}

/// Whether a trigger on `kind` counters, or on any with `wanted` `None`, fires on `count`
/// counters of `put` put on `object`. Only a permanent has counters put on it (see
/// [CR 122.6]): putting counters on an object means "putting counters on that object while
/// it's on the battlefield and also to an object that's given counters as it enters the
/// battlefield." The object is the permanent,
/// the player its controller and the amount the counters put. `whose` tests who put them:
/// `by`, or with `None` the permanent's controller (see [CR 122.6a]): "If the effect doesn’t
/// specify a player, the object’s controller puts those counters on it." A subject may ask that
/// they put them on a permanent of their own ([`Trigger::is_on_putters_own`]).
///
/// [CR 122.6]: https://yawgatog.com/resources/magic-rules/#R1226
/// [CR 122.6a]: https://yawgatog.com/resources/magic-rules/#R1226a
#[cold]
#[inline(never)]
pub(super) fn put<L: Layout>(
    subject: &MatchSubject<'_, L>,
    wanted: Option<CounterKind>,
    (object, put, count, by): Placement<L>,
    whose: impl FnOnce(Seat) -> bool,
    words: impl FnOnce() -> Words,
) -> Option<TriggerInfo<L>> {
    let s = subject.state;
    let putter = || by.unwrap_or_else(|| s.controller(object.slot));
    (wanted.is_none_or(|wanted| wanted == put)
        && s.is_current(object)
        && s.object(object.slot).on_battlefield()
        && whose(putter())
        && subject.matches_put_by(object, words, putter))
    .then(|| TriggerInfo::new(Some(object), s.controller(object.slot), count))
}

/// Whether "when the [threshold]th [kind] counter is put on [subject]" fires on a placement whose
/// number is all the counters of its kind put on the permanent at one time: the permanent had
/// fewer than `threshold` before them and has at least as many now. It carries no amount. The
/// counters put at one time are one event (see [CR 603.2c]): "An ability triggers only once each
/// time its trigger event occurs."
///
/// [CR 603.2c]: https://yawgatog.com/resources/magic-rules/#R6032c
#[cold]
#[inline(never)]
pub(super) fn reached<L: Layout>(
    subject: &MatchSubject<'_, L>,
    (kind, threshold): (CounterKind, u8),
    placed: Placement<L>,
    whose: impl FnOnce(Seat) -> bool,
    words: impl FnOnce() -> Words,
) -> Option<TriggerInfo<L>> {
    let (object, _, count, _) = placed;
    let info = put(subject, Some(kind), placed, whose, words)?;
    let now = subject.state.counters_of(object.slot, kind).to_i64();
    let threshold = i64::from(threshold);
    (now >= threshold && now - count.to_i64() < threshold).then_some(TriggerInfo {
        amount: L::Count::ZERO,
        ..info
    })
}

/// All the counters of `kind` that `placed` put on `object`.
fn put_in_all<L: Layout>(
    placed: &[Option<Placement<L>>],
    object: ObjectRef<L>,
    kind: CounterKind,
) -> Result<L::Count, Full> {
    let mut all = L::Count::ZERO;
    for &(on, of, count, _) in placed.iter().flatten() {
        if on == object && of == kind {
            all = all.checked_add(count).ok_or(Full::here())?;
        }
    }
    Ok(all)
}

/// Has `pending`, an ability that triggered as `e` put counters of one kind on a permanent, carry
/// that kind if its effect names it: "put one of each of those kinds of counters on up to one
/// other target creature" ([`State::carry_counter_kind`]).
#[cold]
#[inline(never)]
pub(super) fn carry_kind<L: Layout>(
    s: &mut State<L>,
    ability: &Ability,
    pending: &mut PendingTrigger<L>,
    e: &MatchedEvent<L>,
) -> Result<(), Full> {
    if let &MatchedEvent::CountersPut { kind, count, .. } = e {
        if ability.puts_triggered_counters() {
            let putter = pending.info.player();
            pending.info = s.carry_counter_kind_count(pending.info, kind, count)?;
            if ability.trigger().is_some_and(Trigger::is_on_putters_own) {
                s.carry_player(pending.info, putter)?;
            }
        } else if ability.puts_triggered_counter_kinds() {
            pending.info = s.carry_counter_kind(pending.info, kind)?;
        }
    }
    Ok(())
}

/// Matches the counters-put event `e` of one placement among several an instruction makes at
/// once, against every listener but the "one or more" ones, which [`match_batched_counters`]
/// matches once the instruction is done. Out of line: only a game
/// with an ability that listens for counters put comes here.
#[cold]
#[inline(never)]
pub(crate) fn match_apart<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    e: &Event<L>,
) -> Result<(), Full> {
    let Some(m) = e.matched_secondary() else {
        return Ok(());
    };
    debug_assert_eq!(m.kind(), EventKind::CountersPut);
    visit_kind(
        s,
        t,
        EventKind::CountersPut,
        &mut |s, trigger, of, words| {
            if trigger.batched {
                return Ok(());
            }
            fire_through(s, t, trigger, of, &m, words)
        },
    )
}

/// Matches each "one or more counters are put on [a permanent]" listener against all the
/// placements one instruction made, which [`match_apart`] left out. It triggers once for each
/// permanent given counters it is about, whatever kinds they were: each permanent is an
/// occurrence of the event (see [CR 603.2c]): "An ability triggers only once each time its
/// trigger event occurs. However, it can trigger repeatedly if one event contains multiple
/// occurrences." The amount is all of the counters put on that permanent that it is about. A
/// trigger that says "on one or more" permanents ([`on_any`]) triggers once for all of them. An
/// ability whose effect names the kinds carries each kind once ([`State::carry_counter_kind`]).
///
/// [CR 603.2c]: https://yawgatog.com/resources/magic-rules/#R6032c
#[cold]
#[inline(never)]
pub(crate) fn match_batched_counters<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    placed: &[Option<Placement<L>>],
) -> Result<(), Full> {
    if placed.is_empty() {
        return Ok(());
    }
    visit_kind(
        s,
        t,
        EventKind::CountersPut,
        &mut |s, trigger, mut of, words| {
            if !trigger.batched {
                return Ok(());
            }
            let on_any = on_any(trigger);
            let reaches = matches!(trigger.event, TriggerEvent::CounterThreshold { .. });
            let ability = super::ability(t, &of);
            let names_kinds = ability.puts_triggered_counter_kinds();
            let names_counts = ability.puts_triggered_counters();
            for (i, &(object, ..)) in placed.iter().flatten().enumerate() {
                let same = |&&(other, ..): &&Placement<L>| on_any || other == object;
                if placed.iter().flatten().take(i).any(|p| same(&p)) {
                    continue;
                }
                let mut all: Option<TriggerInfo<L>> = None;
                for &(object, kind, count, by) in placed.iter().flatten().skip(i).filter(same) {
                    // Whether a number is reached is asked of all the counters put at once.
                    let count = if reaches {
                        put_in_all(placed, object, kind)?
                    } else {
                        count
                    };
                    let e = MatchedEvent::CountersPut {
                        object,
                        kind,
                        count,
                        by,
                    };
                    let Some(info) = fires(s, t, trigger, &mut of, &e, words)? else {
                        continue;
                    };
                    let sum = match all {
                        Some(sum) => TriggerInfo {
                            amount: sum.amount.checked_add(info.amount).ok_or(Full::here())?,
                            ..sum
                        },
                        None => info,
                    };
                    // The packet's handle takes the place of the event's player, so the player
                    // who put the counters is kept beside it.
                    let putter =
                        (all.is_none() && trigger.is_on_putters_own()).then(|| info.player());
                    all = Some(if names_counts {
                        let carried = s.carry_counter_kind_count(sum, kind, count)?;
                        if let Some(putter) = putter {
                            s.carry_player(carried, putter)?;
                        }
                        carried
                    } else if names_kinds {
                        s.carry_counter_kind(sum, kind)?
                    } else {
                        sum
                    });
                }
                if let Some(info) = all {
                    let caused = super::times::Caused::Otherwise;
                    if on_any {
                        zone_batch::queue_batched_zone_trigger(s, t, of, info, words, caused)?;
                    } else {
                        let about = (&trigger.subject, object);
                        zone_batch::queue_for_each_permanent(s, t, of, info, words, about, caused)?;
                    }
                }
            }
            Ok(())
        },
    )
}
