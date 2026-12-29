//! Abilities that trigger as another ability does: "whenever a creature you control attacking
//! causes a triggered ability of that creature to trigger" and "whenever a permanent entering
//! causes a triggered ability to trigger".
//!
//! Implements: none. The trigger module declares the rules of putting triggers on the stack.

use vellum_card::{Cause, Subject};
use vellum_kernel::Number as _;
use vellum_kernel::stacks::TriggerBatch as _;

use super::subject::MatchSubject;
use crate::card::{TriggerEvent, Words};
use crate::fixed::Full;
use crate::layout::Layout;
use crate::replacement::event::EventKind;
use crate::state::{ObjectRef, PendingTrigger, State, TriggerInfo};
use crate::table::GameTable;

/// Matches the ability `tr`, just put on the stack, against the abilities that trigger as it does
/// (see CR 603.3b): "Second, each player, in APNAP order, puts all remaining triggered
/// abilities they control on the stack in any order they choose." The first ability
/// now has a stack position. Record it before choosing its targets so a trigger
/// removed for lack of targets still caused the second ability to trigger. `entering` says that a
/// permanent entering caused it.
#[cold]
#[inline(never)]
pub(super) fn ability_triggered<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    tr: &PendingTrigger<L>,
    entering: bool,
) -> Result<(), Full> {
    if entering || waited_for_an_entry(t, tr) {
        return trigger_on_it(s, t, tr, Cause::Entering, None);
    }
    if let Some(attacker) = attacker_with(t, tr) {
        return trigger_on_it(s, t, tr, Cause::Attacking, Some(attacker));
    }
    Ok(())
}

/// Whether `tr` is a delayed ability that waited for a permanent to enter. It has only the one
/// event, and keeps no note of its cause.
fn waited_for_an_entry<L: Layout>(t: &GameTable, tr: &PendingTrigger<L>) -> bool {
    use vellum_kernel::listener::ClassifiedTrigger;
    (super::ability(t, &tr.of).trigger()).is_some_and(|trigger| {
        trigger.delayed
            && trigger.event != TriggerEvent::PlaysLand
            && matches!(
                ClassifiedTrigger::classify(trigger.event),
                Ok(ClassifiedTrigger::Enters(_))
            )
    })
}

/// The creature whose own ability `tr` is, if its attacking made that trigger.
fn attacker_with<L: Layout>(t: &GameTable, tr: &PendingTrigger<L>) -> Option<ObjectRef<L>> {
    let ability = super::ability(t, &tr.of);
    let attacker = tr.of.source?;
    // One that names its granter keeps that permanent as its object.
    let own = tr.info.object == Some(attacker) || ability.names_granter();
    let attacks = ability.trigger().is_some_and(|trigger| {
        matches!(
            trigger.event,
            TriggerEvent::Attacks
                | TriggerEvent::AttacksBattle
                | TriggerEvent::AttacksWith(_)
                | TriggerEvent::AttacksWithOther(_)
                | TriggerEvent::AttacksWithAtLeast(..)
        )
    });
    (own && attacks).then_some(attacker)
}

/// Queues each ability that triggers as `cause` makes the ability `tr`, now on top of the stack,
/// trigger: about `object`, the creature whose attacking did, if the event has one.
fn trigger_on_it<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    tr: &PendingTrigger<L>,
    cause: Cause,
    object: Option<ObjectRef<L>>,
) -> Result<(), Full> {
    let place = s.stack().len() - 1;
    let kind = match cause {
        Cause::Attacking => EventKind::Attack,
        Cause::Entering => EventKind::Enters,
    };
    super::visit_kind(s, t, kind, &mut |s, trigger, of, words| {
        if trigger.event != (TriggerEvent::AbilityTriggers { cause }) {
            return Ok(());
        }
        let subject = MatchSubject {
            state: s,
            table: t,
            subject: &trigger.subject,
            source: of.source.map(|r| r.slot),
            controller: of.controller.seat(),
        };
        let about = match object {
            Some(object) => subject.matches(object, || {
                words.unwrap_or_else(|| subject.source.map_or(Words::NONE, |slot| s.words_of(slot)))
            }),
            // The table refuses any other subject, since the event names no permanent.
            None => matches!(trigger.subject, Subject::A(vellum_card::Filter::Any)),
        };
        if !about {
            return Ok(());
        }
        // Each token of a stack has the ability, and hears each ability of a batch.
        let batch = if L::Batch::SUPPORTED {
            let hearing = of.source.map_or(1, |source| s.multiplicity(source.slot));
            let count = tr.batch.count().saturating_mul(hearing);
            L::Batch::of(count, false).unwrap_or(tr.batch)
        } else {
            tr.batch
        };
        let info =
            TriggerInfo::new(None, tr.of.controller.seat(), L::Count::ZERO).with_stack_entry(place);
        let words = words.map(|w| s.capture_ability_words(w)).transpose()?;
        super::enqueue(
            s,
            t,
            PendingTrigger {
                of,
                info,
                words,
                batch,
            },
        )
    })
}
