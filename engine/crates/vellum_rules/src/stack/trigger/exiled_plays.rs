//! The abilities that trigger when a card exiled with their source is played
//! ([`TriggerEvent::PlaysExiledWithThis`](vellum_card::TriggerEvent::PlaysExiledWithThis)).
//!
//! Implements: none. Queues the abilities linked to the card as it is played (see CR 607.2a).

use super::subject::MatchSubject;
use super::{enqueue, visit_kind};
use crate::card::TriggerEvent;
use crate::filter::is_for;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::replacement::event::EventKind;
use crate::state::{PendingTrigger, State, TriggerInfo, Zone};
use crate::table::GameTable;
use vellum_kernel::Number as _;

/// Queues the abilities that trigger because `player` is playing the card in `slot`, which is
/// still where it is played from. It is asked then because a card forgets what exiled it as it
/// leaves exile (see CR 400.7), and the queued ability waits until a player would receive
/// priority, by which time the spell has been cast or the land is on the battlefield.
#[inline]
pub(crate) fn played_exiled_with<L: crate::layout::Layout>(
    s: &mut State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
) -> Result<(), Full> {
    if !t.listens_any().hears(EventKind::Played) || s.object(slot).zone() != Zone::Exile {
        return Ok(());
    }
    queue(s, t, player, slot)
}

#[cold]
#[inline(never)]
fn queue<L: crate::layout::Layout>(
    s: &mut State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
) -> Result<(), Full> {
    let Some(source) = s.memos(slot).exiled_with() else {
        return Ok(());
    };
    let played = s.object_ref(slot);
    visit_kind(s, t, EventKind::Played, &mut |s, trigger, of, words| {
        let controller = of.controller.seat();
        if trigger.event != TriggerEvent::PlaysExiledWithThis
            || of.source.map(|r| r.slot) != Some(source)
            || !is_for(&trigger.whose, player, controller)
        {
            return Ok(());
        }
        let subject = MatchSubject {
            state: s,
            table: t,
            subject: &trigger.subject,
            source: Some(source),
            controller,
        };
        if !subject.matches(played, || words.unwrap_or_else(|| s.words_of(source))) {
            return Ok(());
        }
        enqueue(
            s,
            t,
            PendingTrigger {
                of,
                info: TriggerInfo::new(None, player, L::Count::ZERO),
                words: None,
                batch: Default::default(),
            },
        )
    })
}
