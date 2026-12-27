//! Triggered abilities that watch a permanent be destroyed by a spell or ability an opponent
//! controls (see [CR 701.8a](https://yawgatog.com/resources/magic-rules/#R7018a)).
//!
//! Implements: none. Matches destruction triggers under the rules declared by its parent module.

use vellum_kernel::Number as _;

use super::subject::MatchSubject;
use super::{enqueue, of_permanent, other_zones};
use crate::bitboard::Bitboard;
use crate::card::{Trigger, Words};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::replacement::event::EventKind;
use crate::state::{AbilityRef, PendingTrigger, State, TriggerInfo, TriggeredAbility};
use crate::table::GameTable;

/// Matches each ability that triggers when a permanent is destroyed by a spell or ability that
/// `by` controls, against `destroyed` (the permanents still being destroyed after replacement
/// effects, before any leaves the battlefield).
#[cold]
#[inline(never)]
pub(crate) fn match_destroyed_by_opponent<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    destroyed: Bitboard<L::Slot>,
    by: Seat,
) -> Result<(), Full> {
    if destroyed.is_empty() || !t.listens_anywhere().hears(EventKind::DestroyedByOpponent) {
        return Ok(());
    }
    let kind = EventKind::DestroyedByOpponent;
    let mut to_enqueue = Vec::new();
    for i in 0..s.battlefield().len() {
        let slot = s.battlefield()[i];
        let what = s.definition(slot);
        if !what.may_listen(t).hears(kind) {
            continue;
        }
        let (card, face) = what.record(t);
        let words = s.words_of(slot);
        let of = of_permanent(s, slot, card, face, TriggeredAbility::default());
        for l in t.listeners(card, face, kind) {
            if !l.trigger.batched && s.has_ability(slot, l.ability) {
                let ability = TriggeredAbility::own(l.ability);
                collect_matches(
                    s,
                    t,
                    destroyed,
                    by,
                    l.trigger,
                    AbilityRef { ability, ..of },
                    words,
                    &mut to_enqueue,
                );
            }
        }
    }
    for pending in to_enqueue {
        enqueue(s, t, pending)?;
    }
    if t.listens_granted().hears(kind) && !s.grant_rows().is_empty() {
        other_zones::match_granted(s, t, kind, None, &mut |s, trigger, of, words| {
            let mut granted = Vec::new();
            let resolved = words.unwrap_or_else(|| {
                of.source
                    .map_or(Words::NONE, |source| s.words_of(source.slot))
            });
            collect_matches(s, t, destroyed, by, trigger, of, resolved, &mut granted);
            for mut pending in granted {
                if let Some(words) = words {
                    pending.words = Some(s.capture_ability_words(words)?);
                }
                enqueue(s, t, pending)?;
            }
            Ok(())
        })?;
    }
    Ok(())
}

#[expect(clippy::too_many_arguments, reason = "trigger matching context")]
fn collect_matches<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    destroyed: Bitboard<L::Slot>,
    by: Seat,
    trigger: &Trigger,
    of: AbilityRef<L, TriggeredAbility>,
    words: Words,
    out: &mut Vec<PendingTrigger<L>>,
) {
    let controller = of.controller.seat();
    if !s.opponents_of(controller).contains(by) {
        return;
    }
    let subject = MatchSubject {
        state: s,
        table: t,
        subject: &trigger.subject,
        source: of.source.map(|source| source.slot),
        controller,
    };
    for destroyed_slot in destroyed.sorted(|slot| slot) {
        let object = s.object_ref(destroyed_slot);
        if subject.matches(object, || words) {
            out.push(PendingTrigger {
                of,
                info: TriggerInfo::new(Some(object), by, L::Count::ZERO),
                words: None,
                batch: Default::default(),
            });
        }
    }
}
