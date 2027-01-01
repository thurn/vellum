//! Abilities that trigger as another ability does: "whenever a creature you control attacking
//! causes a triggered ability of that creature to trigger", "whenever a permanent entering
//! causes a triggered ability to trigger" and "whenever a creature entering under an opponent's
//! control causes a triggered ability of that creature to trigger".
//!
//! Implements: none. The trigger module declares the rules of putting triggers on the stack.

use vellum_card::{Cause, Subject, Trigger};
use vellum_kernel::Number as _;
use vellum_kernel::stacks::TriggerBatch as _;
use vellum_kernel::state::Entrant;

use super::subject::MatchSubject;
use crate::card::{TriggerEvent, Words};
use crate::fixed::Full;
use crate::layout::Layout;
use crate::replacement::event::EventKind;
use crate::state::{ObjectRef, PendingTrigger, State, TriggerInfo, Zone};
use crate::table::{Capability, GameTable};

/// [`super::queue`] in a game where abilities trigger on abilities triggering: queues `pending`,
/// and behind it each ability that triggers as it does ([`PendingTrigger::hearing`]). Those are
/// found now and not as `pending` is put on the stack, because their own permanents may leave
/// before then (see CR 603.2): "Whenever a game event or game state matches a triggered ability's
/// trigger event, that ability automatically triggers." `merge_alike` is as for
/// [`State::queue_trigger_coalescing`].
#[cold]
#[inline(never)]
pub(super) fn queue_heard<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    mut pending: PendingTrigger<L>,
    merge_alike: bool,
) -> Result<(), Full> {
    if pending.info.awaits_stack_entry() {
        return s.queue_trigger_apart(pending);
    }
    super::note_resolutions(s, t, &mut pending);
    let entering = pending.of.controller.take_entering();
    let place = s.triggers().len();
    s.queue_trigger_apart(pending)?;
    if s.triggers().len() == place {
        // Its controller has left the game.
        return Ok(());
    }
    ability_triggered(s, t, &pending, entering)?;
    if L::Batch::SUPPORTED && t.batches() && s.triggers().len() == place + 1 {
        let unheard = s.take_trigger(place);
        return s.queue_trigger_coalescing(unheard, merge_alike);
    }
    Ok(())
}

/// Has the abilities that triggered as `tr` did name it, which is about to be put on the stack:
/// they wait behind `index`, the place among the waiting abilities that `tr` was just taken from,
/// or behind the rest of its batch if `peeled`. They are put on the stack after every other waiting
/// ability (see CR 603.3b): "Second, each player, in APNAP order, puts all remaining triggered
/// abilities they control on the stack in any order they choose." That `tr` may be removed for
/// lack of targets does not matter, since it has still triggered.
#[cold]
#[inline(never)]
pub(super) fn name_entry<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    tr: &PendingTrigger<L>,
    index: usize,
    peeled: bool,
) -> Result<(), Full> {
    let place = s.stack().len();
    let mut at = if peeled { index + 1 } else { index };
    while let Some(&heard) = s.triggers().get(at)
        && heard.info.awaits_stack_entry()
    {
        if peeled {
            at += 1;
        } else {
            s.take_trigger(at);
        }
        // Each token of a stack has the ability, and hears each ability of a batch.
        let batch = if L::Batch::SUPPORTED {
            let count = tr.batch.count().saturating_mul(heard.batch.count());
            L::Batch::of(count, false).unwrap_or(tr.batch)
        } else {
            tr.batch
        };
        // The event names the ability's own source or nothing. With its source, the ability is kept
        // if it leaves the stack before this one resolves, which then still copies it. The source
        // may have been set apart from its stack of tokens since.
        let object = heard.info.object.and(tr.of.source);
        let info =
            TriggerInfo::new(object, heard.info.player(), L::Count::ZERO).with_stack_entry(place);
        let named = PendingTrigger {
            info,
            batch,
            ..heard
        };
        if L::Batch::SUPPORTED && t.batches() {
            s.queue_trigger(named)?;
        } else {
            s.queue_trigger_apart(named)?;
        }
    }
    Ok(())
}

/// Whether the same abilities triggered as the waiting abilities at `a` and `b` did, so that those
/// may be put on the stack in either order.
#[cold]
#[inline(never)]
pub(super) fn heard_alike<L: Layout>(s: &State<L>, a: usize, b: usize) -> bool {
    let hearing = |index| {
        (PendingTrigger::hearing(s.triggers(), index).iter())
            .map(|heard| (heard.of, heard.info.player(), heard.words, heard.batch))
    };
    hearing(a).eq(hearing(b))
}

/// Matches the ability `tr`, just queued, against the abilities that trigger as it does. `entering`
/// says that a permanent entering caused it, and whether that was the ability's own source.
fn ability_triggered<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    tr: &PendingTrigger<L>,
    entering: Option<Entrant>,
) -> Result<(), Full> {
    if entering.is_some() || waited_for_an_entry(t, tr) {
        trigger_on_it(s, t, tr, Cause::Entering, None)?;
        if entering == Some(Entrant::Source) {
            return trigger_on_it(s, t, tr, Cause::OwnEntry, tr.of.source);
        }
        return Ok(());
    }
    if is_final_chapter(s, t, tr) {
        return trigger_on_it(s, t, tr, Cause::FinalChapter, None);
    }
    if let Some(attacker) = attacker_with(t, tr) {
        return trigger_on_it(s, t, tr, Cause::Attacking, Some(attacker));
    }
    Ok(())
}

/// Whether the entry of `object`, which `trigger` accepts, is that of the ability's own source. One
/// that says "another" sees only the others of the stack of tokens that its source is in.
pub(super) fn entrant<L: Layout>(
    trigger: &Trigger,
    source: Option<ObjectRef<L>>,
    object: ObjectRef<L>,
) -> Entrant {
    if source == Some(object) && !matches!(trigger.subject, Subject::Another(_)) {
        Entrant::Source
    } else {
        Entrant::Other
    }
}

/// Queues the batch `pending` of triggers of one ability. Of a stack of tokens with "whenever a
/// creature enters" that entered together, each token triggers for itself and for each of the
/// others, and only the first of these is caused by its own entry ([`Cause::OwnEntry`]), so the two
/// are queued apart.
#[inline]
pub(super) fn queue_batch<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    trigger: &Trigger,
    mut pending: PendingTrigger<L>,
    merge_alike: bool,
) -> Result<(), Full> {
    if t.can(Capability::AbilityTriggers) {
        let Some((own, others)) = split_own_entries(s, trigger, pending) else {
            return queue_heard(s, t, pending, merge_alike);
        };
        queue_heard(s, t, own, merge_alike)?;
        return queue_heard(s, t, others, merge_alike);
    }
    super::note_resolutions(s, t, &mut pending);
    s.queue_trigger_coalescing(pending, merge_alike)
}

/// The triggers of `pending` that the entry of each token itself caused, and those that the entry
/// of another token of the same stack did, if it holds both.
#[cold]
#[inline(never)]
fn split_own_entries<L: Layout>(
    s: &State<L>,
    trigger: &Trigger,
    pending: PendingTrigger<L>,
) -> Option<(PendingTrigger<L>, PendingTrigger<L>)> {
    let (mut own, mut others) = (pending, pending);
    if others.of.controller.take_entering() != Some(Entrant::Source)
        || !matches!(trigger.subject, Subject::A(_) | Subject::ThisOr(_))
    {
        return None;
    }
    // The count is one trigger for each token of the stack and each that entered.
    let tokens = s.multiplicity(pending.of.source?.slot);
    let count = pending.batch.count();
    if tokens <= 1 || count <= tokens {
        return None;
    }
    let entered = count / tokens;
    others.of.controller.note_entering(Entrant::Other);
    own.batch = L::Batch::of(entered, pending.batch.per_member())?;
    others.batch = L::Batch::of(count - entered, pending.batch.per_member())?;
    Some((own, others))
}

/// Whether `tr` is the final chapter ability of a Saga (see [CR 715.2d]): "A Saga's final chapter
/// number is the greatest value among chapter abilities it has." The amount the trigger carries
/// is the chapter that triggered it.
///
/// [CR 715.2d]: https://yawgatog.com/resources/magic-rules/#R7152d
#[allow(
    clippy::disallowed_methods,
    reason = "reads the printed final chapter of a Saga that has left the battlefield"
)]
fn is_final_chapter<L: Layout>(s: &State<L>, t: &GameTable, tr: &PendingTrigger<L>) -> bool {
    if super::ability(t, &tr.of).chapter_numbers().is_none() {
        return false;
    }
    let current = tr
        .of
        .source
        .filter(|&saga| s.is_current(saga) && s.object(saga.slot).zone() == Zone::Battlefield);
    let last = current.map_or_else(
        || {
            let abilities = t.def(tr.of.card).face(tr.of.face).abilities.iter();
            abilities
                .filter_map(|a| a.chapter_numbers().map(|(_, end)| end))
                .max()
        },
        |saga| crate::saga::saga_chapters(s, t, saga.slot),
    );
    last.is_some_and(|last| tr.info.amount == L::Count::from(last))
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

/// Queues each ability that triggers as `cause` makes the ability `tr`, the last one waiting,
/// trigger: about `object`, the permanent whose attacking or entering did, if the event has one.
/// That permanent may have left already, and is then matched as it last was.
fn trigger_on_it<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    tr: &PendingTrigger<L>,
    cause: Cause,
    object: Option<ObjectRef<L>>,
) -> Result<(), Full> {
    let kind = match cause {
        Cause::Attacking => EventKind::Attack,
        // All are indexed with entries (`EntersTrigger::AbilityTriggers`).
        Cause::Entering | Cause::OwnEntry | Cause::FinalChapter => EventKind::Enters,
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
            Some(object) => subject.matches_source(object, || {
                words.unwrap_or_else(|| subject.source.map_or(Words::NONE, |slot| s.words_of(slot)))
            }),
            // The table refuses any other subject, since the event names no permanent.
            None => matches!(trigger.subject, Subject::A(vellum_card::Filter::Any)),
        };
        // "A Saga you control": the chapter ability's controller is the Saga's.
        let theirs = cause != Cause::FinalChapter
            || s.is_for(
                &trigger.whose,
                tr.of.controller.seat(),
                of.controller.seat(),
            );
        if !about || !theirs {
            return Ok(());
        }
        // Each token of a stack has the ability.
        let batch = if L::Batch::SUPPORTED {
            let hearing = of.source.map_or(1, |source| s.multiplicity(source.slot));
            L::Batch::of(hearing, false).unwrap_or(L::Batch::ONE)
        } else {
            L::Batch::ONE
        };
        let info = TriggerInfo::new(object, tr.of.controller.seat(), L::Count::ZERO)
            .awaiting_stack_entry();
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
