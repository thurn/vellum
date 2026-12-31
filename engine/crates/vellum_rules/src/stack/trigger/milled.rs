//! Triggers on milled cards: "whenever a player mills a nonland card" and "whenever one or more
//! nonland cards are milled" ([`vellum_card::Trigger::mills`]), and "whenever an opponent mills one
//! or more cards" ([`crate::card::TriggerEvent::MillsBatch`]).
//!
//! Implements: none. The trigger module declares the rules of trigger events (CR 603.2).

use vellum_kernel::Number as _;

use super::subject::MatchSubject;
use super::times::Caused;
use super::zone_batch::queue_batched_zone_trigger;
use super::{ability, match_built, visit_kind};
use crate::bitboard::Bitboard;
use crate::card::{Trigger, Words};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::replacement::event::{EventKind, MatchedEvent};
use crate::state::{AbilityRef, State, TriggerInfo, TriggeredAbility};
use crate::table::GameTable;

/// Matches the cards that players milled in one instruction, each card where it went, against the
/// abilities that trigger on them. `piles` gives each player who milled at least one card, in turn
/// order, and those cards. All of them have moved, so an ability of a card milled with the others
/// that works in the graveyard sees them. Callers gate this on [`EventKind::Acted`].
///
/// "Whenever a player mills a nonland card" triggers for each card, and "whenever one or more
/// nonland cards are milled" once for the instruction (see [CR 603.2c]): "An ability triggers only
/// once each time its trigger event occurs. However, it can trigger repeatedly if one event contains
/// multiple occurrences."
///
/// [CR 603.2c]: https://yawgatog.com/resources/magic-rules/#R6032c
#[cold]
#[inline(never)]
pub(crate) fn milled<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    piles: &[(Seat, Bitboard<L::Slot>)],
) -> Result<(), Full> {
    for &(player, _) in piles {
        match_built(s, t, &MatchedEvent::MillsBatch { player })?;
    }
    visit_kind(s, t, EventKind::Acted, &mut |s, trigger, of, words| {
        // Once for each player whose mill included such a card (see CR 603.2c).
        if trigger.is_of_some_cards_milled() {
            for &(player, cards) in piles {
                if !matching(s, t, trigger, of, (player, cards), words).is_empty() {
                    let info = TriggerInfo::new(None, player, L::Count::ZERO);
                    queue_batched_zone_trigger(s, t, of, info, words, Caused::Otherwise)?;
                }
            }
            return Ok(());
        }
        if !trigger.is_of_milled_cards() {
            return Ok(());
        }
        let mut count = 0_u64;
        let mut first = None;
        for &(player, cards) in piles {
            let named = matching(s, t, trigger, of, (player, cards), words);
            if trigger.batched {
                if !named.is_empty() {
                    first.get_or_insert(player);
                }
                count += u64::from(s.unstacked(named).count());
                continue;
            }
            // An ability that never names the card keeps none, so that its triggers for several
            // cards are the same and nobody is asked for their order.
            let names_card = !named.is_empty() && ability(t, &of).names_triggered_object();
            for card in s.unstacked(named).sorted(|card| card) {
                let object = names_card.then(|| s.object_ref(card));
                let info = TriggerInfo::new(object, player, L::Count::ZERO);
                queue_batched_zone_trigger(s, t, of, info, words, Caused::Otherwise)?;
            }
        }
        if let Some(player) = first {
            let count = L::Count::try_from_u64(count).ok_or_else(Full::here)?;
            let info = TriggerInfo::new(None, player, count);
            queue_batched_zone_trigger(s, t, of, info, words, Caused::Otherwise)?;
        }
        Ok(())
    })
}

/// The cards of `cards`, which `player` milled, that the `trigger` of the ability `of` is about.
fn matching<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    trigger: &Trigger,
    of: AbilityRef<L, TriggeredAbility>,
    (player, cards): (Seat, Bitboard<L::Slot>),
    words: Option<Words>,
) -> Bitboard<L::Slot> {
    let controller = of.controller.seat();
    if !s.is_for(&trigger.whose, player, controller) {
        return Bitboard::EMPTY;
    }
    let source = of.source.map(|source| source.slot);
    let subject = MatchSubject {
        state: s,
        table: t,
        subject: &trigger.subject,
        source,
        controller,
    };
    cards.filter(|card| {
        subject.matches(s.object_ref(card), || {
            words.unwrap_or_else(|| source.map_or(Words::NONE, |slot| s.words_of(slot)))
        })
    })
}
