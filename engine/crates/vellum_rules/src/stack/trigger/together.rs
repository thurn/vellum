//! Abilities that trigger when "one or more" creatures fight or become blocked, once for all the
//! creatures that do at one time.
//!
//! Implements: none. The trigger module declares the rules of trigger events (see CR 603.2).

use super::subject::MatchSubject;
use super::times::Caused;
use super::visit_kind;
use super::zone_batch::queue_batched_zone_trigger;
use crate::bitboard::Bitboard;
use crate::card::Words;
use crate::fixed::Full;
use crate::layout::Layout;
use crate::replacement::event::EventKind;
use crate::state::{State, TriggerInfo};
use crate::table::GameTable;

/// Matches `creatures`, which fought each other or became blocked together, as `kind` says, against
/// the abilities that watch "one or more" creatures do so
/// ([`vellum_card::Trigger::is_of_creatures_together`]). Each triggers once if any of them is one it
/// is about (see [CR 603.2c]): "An ability triggers only once each time its trigger event occurs."
/// It names none of them. Only a game with such an ability comes here.
///
/// [CR 603.2c]: https://yawgatog.com/resources/magic-rules/#R6032c
#[cold]
#[inline(never)]
pub(crate) fn match_together<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    kind: EventKind,
    creatures: Bitboard<L::Slot>,
) -> Result<(), Full> {
    if creatures.is_empty() {
        return Ok(());
    }
    visit_kind(s, t, kind, &mut |s, trigger, of, words| {
        if !trigger.is_of_creatures_together() {
            return Ok(());
        }
        let source = of.source.map(|source| source.slot);
        let controller = of.controller.seat();
        let own = words.unwrap_or_else(|| source.map_or(Words::NONE, |slot| s.words_of(slot)));
        let subject = MatchSubject {
            state: s,
            table: t,
            subject: &trigger.subject,
            source,
            controller,
        };
        if !creatures.any(|slot| subject.matches(s.object_ref(slot), || own)) {
            return Ok(());
        }
        let info = TriggerInfo::new(None, controller, vellum_kernel::Number::ZERO);
        queue_batched_zone_trigger(s, t, of, info, words, Caused::Otherwise)?;
        Ok(())
    })
}
