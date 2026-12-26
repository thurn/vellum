//! "Whenever you and/or at least one permanent you control becomes the target"
//! ([`vellum_card::Trigger::or_you`]).
//!
//! Implements: none. Matches a trigger on what one spell or ability targets as a whole.

use vellum_kernel::{Number as _, PlayerSet};

use super::subject::MatchSubject;
use super::{ability, enqueue, visit_kind};
use crate::bitboard::Bitboard;
use crate::card::Words;
use crate::filter::is_for;
use crate::fixed::Full;
use crate::layout::Layout;
use crate::replacement::event::EventKind;
use crate::state::{PendingTrigger, State, TriggerInfo, Zone};
use crate::table::GameTable;

/// Matches the abilities that wait for their controller or a permanent they control to become
/// a target, once for the spell or ability at `place` on the stack, however many of `players`
/// and `objects`, its new targets, are theirs (see CR 603.2c: "An ability triggers only once
/// each time its trigger event occurs."). An event names one object, so these are matched
/// against all the targets together and not through the event of each object.
#[cold]
#[inline(never)]
pub(crate) fn you_or_yours<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    place: usize,
    objects: Bitboard<L::Slot>,
    players: PlayerSet,
) -> Result<(), Full> {
    let entry = &s.stack()[place];
    let controller = entry.controller();
    let spell = entry.spell();
    visit_kind(s, t, EventKind::Targeted, &mut |s, trigger, of, words| {
        let you = of.controller.seat();
        if !trigger.or_you || !is_for(&trigger.whose, controller, you) {
            return Ok(());
        }
        let source = of.source.map(|r| r.slot);
        let subject = MatchSubject {
            state: s,
            table: t,
            subject: &trigger.subject,
            source,
            controller: you,
        };
        let words = words.unwrap_or_else(|| source.map_or(Words::NONE, |slot| s.words_of(slot)));
        let hit = players.contains(you)
            || objects.any(|slot| {
                s.object(slot).zone() == Zone::Battlefield
                    && subject.matches(s.object_ref(slot), || words)
            });
        if !hit {
            return Ok(());
        }
        let info = TriggerInfo::new(spell, controller, L::Count::ZERO);
        let info = match spell {
            Some(_) => info,
            None => info.with_stack_entry(place),
        };
        debug_assert!(ability(t, &of).trigger().is_some());
        let pending = PendingTrigger {
            of,
            info,
            words: None,
            batch: Default::default(),
        };
        enqueue(s, t, pending)
    })
}
