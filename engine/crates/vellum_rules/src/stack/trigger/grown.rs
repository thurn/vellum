//! The abilities that trigger when a creature trains
//! ([`TriggerEvent::Trains`](vellum_card::TriggerEvent::Trains)), evolves
//! ([`TriggerEvent::Evolves`](vellum_card::TriggerEvent::Evolves)) or mentors another
//! ([`TriggerEvent::Mentors`](vellum_card::TriggerEvent::Mentors)).
//!
//! Implements: none. Queues the abilities that training, evolve and mentor abilities make trigger.

use super::subject::MatchSubject;
use super::{enqueue, times, visit_kind};
use crate::card::{TriggerEvent, Words};
use crate::fixed::Full;
use crate::layout::Layout;
use crate::replacement::event::EventKind;
use crate::state::{ObjectRef, PendingTrigger, State, TriggerInfo};
use crate::table::GameTable;
use vellum_kernel::Number as _;
use vellum_kernel::stacks::TriggerBatch as _;

/// Queues the abilities that trigger on `event`, which is [`TriggerEvent::Trains`] or
/// [`TriggerEvent::Evolves`], because a training or evolve ability of `creature` put one or more
/// +1/+1 counters on it as it resolved (see CR 702.149c, see CR 702.100b). No game event says which
/// ability put counters, so nothing matches these: they trigger as the counters are put, and wait
/// with the other triggers until a player would receive priority. An ability that resolves after
/// its creature has left puts no counter, so nothing trains or evolves then. Each records the
/// creature as its object and the creature's controller as its player. Each token of a stack is a
/// creature that trained or evolved for itself.
///
/// `event` is [`TriggerEvent::Mentors`] as a mentor ability of `creature` resolves (see [CR 702.134c]):
/// "An ability that triggers whenever a creature mentors another creature triggers whenever a
/// mentor ability whose source is the first creature and whose target is the second creature
/// resolves." It asks for no counter, and `grown` is then the target, which the abilities record
/// as their object. Otherwise `grown` is `creature` itself.
///
/// [CR 702.134c]: https://yawgatog.com/resources/magic-rules/#R702134c
///
/// The abilities are indexed as listeners for counters put, so only a game with one that
/// listens for those comes here, and the layer results must be fresh.
#[cold]
#[inline(never)]
pub(crate) fn grown<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    creature: ObjectRef<L>,
    grown: ObjectRef<L>,
    event: TriggerEvent,
) -> Result<(), Full> {
    if !s.is_current(creature) || !s.object(creature.slot).on_battlefield() {
        return Ok(());
    }
    let info = TriggerInfo::new(Some(grown), s.controller(creature.slot), L::Count::ZERO);
    visit_kind(
        s,
        t,
        EventKind::CountersPut,
        &mut |s, trigger, of, words| {
            if trigger.event != event {
                return Ok(());
            }
            let subject = MatchSubject {
                state: s,
                table: t,
                subject: &trigger.subject,
                source: of.source.map(|r| r.slot),
                controller: of.controller.seat(),
            };
            let named =
                || words.unwrap_or_else(|| of.source.map_or(Words::NONE, |r| s.words_of(r.slot)));
            if subject.matches(creature, named) {
                let words = (words.map(|words| s.capture_ability_words(words))).transpose()?;
                let batch = if L::Batch::SUPPORTED {
                    let subject = &trigger.subject;
                    let Some(batch) = times::look_back_batch(s, subject, of.source, creature)
                    else {
                        return Ok(());
                    };
                    batch
                } else {
                    Default::default()
                };
                let pending = PendingTrigger {
                    of,
                    info,
                    words,
                    batch,
                };
                enqueue(s, t, pending)?;
            }
            Ok(())
        },
    )
}
