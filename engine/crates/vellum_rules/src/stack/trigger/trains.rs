//! The abilities that trigger when a creature trains
//! ([`TriggerEvent::Trains`](vellum_card::TriggerEvent::Trains)).
//!
//! Implements: none. Queues the abilities a training ability makes trigger (see CR 702.149c).

use super::subject::MatchSubject;
use super::{enqueue, visit_kind};
use crate::card::{TriggerEvent, Words};
use crate::fixed::Full;
use crate::layout::Layout;
use crate::replacement::event::EventKind;
use crate::state::{ObjectRef, PendingTrigger, State, TriggerInfo};
use crate::table::GameTable;
use vellum_kernel::Number as _;

/// Queues the abilities that trigger because a training ability of `creature` put one or more
/// +1/+1 counters on it as it resolved (see CR 702.149c). No game event says which ability put
/// counters, so nothing matches these: they trigger as the counters are put, and wait with the
/// other triggers until a player would receive priority. A training ability that resolves
/// after its creature has left puts no counter, so nothing trains then. Each records the
/// creature as its object and the creature's controller as its player.
///
/// The abilities are indexed as listeners for counters put, so only a game with one that
/// listens for those comes here, and the layer results must be fresh.
#[cold]
#[inline(never)]
pub(crate) fn trained<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    creature: ObjectRef<L>,
) -> Result<(), Full> {
    if !s.is_current(creature) || !s.object(creature.slot).on_battlefield() {
        return Ok(());
    }
    let info = TriggerInfo::new(Some(creature), s.controller(creature.slot), L::Count::ZERO);
    visit_kind(
        s,
        t,
        EventKind::CountersPut,
        &mut |s, trigger, of, words| {
            if trigger.event != TriggerEvent::Trains {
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
                let trained = PendingTrigger {
                    of,
                    info,
                    words,
                    batch: Default::default(),
                };
                enqueue(s, t, trained)?;
            }
            Ok(())
        },
    )
}
