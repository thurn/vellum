//! Matching batched combat-damage triggers (`Event::CombatDamageBatch`), carrying the total
//! combat damage dealt to that player or battle by the creatures the trigger matches.
//!
//! Implements: none. Matches combat-damage batches under the parent module's trigger rules.

use vellum_kernel::Number as _;

use super::fires;
use super::subject::MatchSubject;
use crate::bitboard::Bitboard;
use crate::card::{Trigger, TriggerEvent, Words};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::replacement::event::{EventKind, MatchedEvent, Recipient};
use crate::state::{AbilityRef, State, TriggeredAbility};
use crate::table::GameTable;

/// One source's combat damage to one recipient. Only unused slots in the fixed queue
/// have no recipient.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub(crate) struct CombatAmount<L: Layout> {
    pub to: Option<Recipient<L>>,
    pub source: L::Slot,
    pub amount: L::Count,
}

/// Matches every listener and delayed trigger for a batch of combat damage dealt by `sources`
/// (controlled by `controller`) to `player` (or with `battle`, to a battle `player` protects),
/// setting each matching trigger's carried amount to the total combat damage dealt by the
/// creatures in `sources` that the trigger's subject accepts (see [CR 510.2]).
///
/// [CR 510.2]: https://yawgatog.com/resources/magic-rules/#R5102
#[cold]
#[inline(never)]
pub(crate) fn match_combat_damage_batch<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    (controller, player, battle): (Seat, Seat, bool),
    sources: Bitboard<L::Slot>,
    recipient: Recipient<L>,
    amounts: &[CombatAmount<L>],
) -> Result<(), Full> {
    let matched = MatchedEvent::CombatDamageBatch {
        controller,
        player,
        battle,
        sources,
    };
    if t.listens_anywhere().hears(EventKind::CombatDamageBatch) {
        super::visit_kind(
            s,
            t,
            EventKind::CombatDamageBatch,
            &mut |s, trigger, of, words| {
                fire_combat_batch(
                    s, t, trigger, of, &matched, sources, recipient, amounts, words,
                )
            },
        )?;
    }
    if !s.delayed().is_empty() {
        super::match_delayed_event(s, t, &matched)?;
    }
    Ok(())
}

#[allow(clippy::too_many_arguments, reason = "combat batch matching context")]
fn fire_combat_batch<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    trigger: &Trigger,
    mut of: AbilityRef<L, TriggeredAbility>,
    e: &MatchedEvent<L>,
    sources: Bitboard<L::Slot>,
    recipient: Recipient<L>,
    amounts: &[CombatAmount<L>],
    words: Option<Words>,
) -> Result<(), Full> {
    let Some(mut info) = fires(s, t, trigger, &mut of, e, words)? else {
        return Ok(());
    };
    if matches!(
        trigger.event,
        TriggerEvent::CombatDamageBatch | TriggerEvent::CombatDamageBatchOrBattle
    ) {
        let source_slot = of.source.map(|src| src.slot);
        let resolved_words =
            words.unwrap_or_else(|| source_slot.map_or(Words::NONE, |slot| s.words_of(slot)));
        let subject = MatchSubject {
            state: s,
            table: t,
            subject: &trigger.subject,
            source: source_slot,
            controller: of.controller.seat(),
        };
        let mut total = 0_i64;
        for entry in amounts {
            if entry.to == Some(recipient)
                && sources.contains(entry.source)
                && subject.matches_source(s.object_ref(entry.source), || resolved_words)
            {
                total = total
                    .checked_add(entry.amount.to_i64())
                    .ok_or_else(Full::here)?;
            }
        }
        info.amount = L::Count::try_from_i64(total).ok_or_else(Full::here)?;
    }
    super::fire_matched(s, t, trigger, of, e, info, words, None)
}

/// Matches every `CombatDamageToPlayersTogether` listener once across all players dealt combat
/// damage in this step (see [CR 510.2], [CR 603.2c]).
///
/// [CR 510.2]: https://yawgatog.com/resources/magic-rules/#R5102
/// [CR 603.2c]: https://yawgatog.com/resources/magic-rules/#R6032c
#[cold]
#[inline(never)]
pub(crate) fn match_combat_damage_players_together<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    all_sources: Bitboard<L::Slot>,
    players: &crate::layout::PerPlayer<L, Bitboard<L::Slot>>,
    amounts: &[CombatAmount<L>],
) -> Result<(), Full> {
    if !t.listens_anywhere().hears(EventKind::CombatDamageBatch) {
        return Ok(());
    }
    let matched = MatchedEvent::CombatDamageToPlayersTogether {
        sources: all_sources,
    };
    super::visit_kind(
        s,
        t,
        EventKind::CombatDamageBatch,
        &mut |s, trigger, of, words| {
            fire_combat_players_together(s, t, trigger, of, &matched, players, amounts, words)
        },
    )
}

#[allow(clippy::too_many_arguments, reason = "combat batch matching context")]
fn fire_combat_players_together<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    trigger: &Trigger,
    mut of: AbilityRef<L, TriggeredAbility>,
    e: &MatchedEvent<L>,
    players: &crate::layout::PerPlayer<L, Bitboard<L::Slot>>,
    amounts: &[CombatAmount<L>],
    words: Option<Words>,
) -> Result<(), Full> {
    if trigger.event == TriggerEvent::OpponentsHitTogether {
        let controller = of.controller.seat();
        let mut dealers = Bitboard::EMPTY;
        for opponent in s.opponents_of(controller).in_seat_order() {
            dealers |= players[opponent.index()];
        }
        if dealers.is_empty() {
            return Ok(());
        }
        let matched = MatchedEvent::CombatDamageToPlayersTogether { sources: dealers };
        let Some(info) = fires(s, t, trigger, &mut of, &matched, words)? else {
            return Ok(());
        };
        return super::fire_matched(s, t, trigger, of, &matched, info, words, None);
    }
    let TriggerEvent::CombatDamageToPlayersTogether(filter) = trigger.event else {
        return Ok(());
    };
    let Some(mut info) = fires(s, t, trigger, &mut of, e, words)? else {
        return Ok(());
    };
    let controller = of.controller.seat();
    let source_slot = of.source.map(|src| src.slot);
    let resolved_words =
        words.unwrap_or_else(|| source_slot.map_or(Words::NONE, |slot| s.words_of(slot)));
    let filter_subject = vellum_card::Subject::A(*filter);
    let subject = MatchSubject {
        state: s,
        table: t,
        subject: &filter_subject,
        source: source_slot,
        controller,
    };
    let mut matched_any = false;
    let mut total = 0_i64;
    for player in s.players().in_seat_order() {
        if !crate::filter::is_for(&trigger.whose, player, controller) {
            continue;
        }
        let dealt_to = players[player.index()];
        if dealt_to.is_empty() {
            continue;
        }
        for entry in amounts {
            if entry.to == Some(Recipient::Player(player))
                && dealt_to.contains(entry.source)
                && subject.matches_source(s.object_ref(entry.source), || resolved_words)
            {
                matched_any = true;
                total = total
                    .checked_add(entry.amount.to_i64())
                    .ok_or_else(Full::here)?;
            }
        }
    }
    if !matched_any {
        return Ok(());
    }
    info.amount = L::Count::try_from_i64(total).ok_or_else(Full::here)?;
    super::fire_matched(s, t, trigger, of, e, info, words, None)
}
