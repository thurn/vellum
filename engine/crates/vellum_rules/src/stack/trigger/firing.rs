//! Queueing an ability whose trigger event matched: its intervening "if", what it carries of the
//! event, its limits, and how many times it triggers.
//!
//! Implements: none. The trigger module declares the rules of trigger events (see CR 603.2).

use vellum_kernel::stacks::{TokenMultiplicity as _, TriggerBatch as _};
use vellum_kernel::{Number as _, UnsignedNumber as _};

use super::{
    ability, attack, attacked, batches, blocked, caused, counters, damage, fires, limits,
    permanents, queue, spell_targets, times, within_limit,
};
use crate::card::{Trigger, TriggerEvent, Words};
use crate::combat::damage::excess_this_turn;
use crate::fixed::Full;
use crate::layout::Layout;
use crate::replacement::event::MatchedEvent;
use crate::state::{AbilityRef, ObjectRef, PendingTrigger, State, TriggerInfo, TriggeredAbility};
use crate::table::{Capability, GameTable};

/// Whether the intervening "if" of `pending`, which triggered on `e`, holds. Has it carry what its
/// ability names of the event: the attackers declared, which the condition may ask about, or what
/// became attached, or the kind of counter put.
#[inline]
fn holds_carrying<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    trigger: &Trigger,
    pending: &mut PendingTrigger<L>,
    e: &MatchedEvent<L>,
    words: Option<Words>,
) -> Result<bool, Full> {
    if let Some(holds) = attack::holds_precarried(s, t, trigger, pending, e, words)? {
        return Ok(holds);
    }
    let a = ability(t, &pending.of);
    let holds = crate::interpret::condition_holds_through(s, t, pending, a, words)
        || (excess_this_turn::asks(t) && excess_this_turn::awaits_the_rest(s, a, e));
    if holds {
        if let TriggerEvent::BecomesAttached { .. } = trigger.event {
            permanents::carry_attachment(s, pending, e)?;
        } else if matches!(
            trigger.event,
            TriggerEvent::CombatDamageBatch | TriggerEvent::CombatDamageBatchOrBattle
        ) {
            attack::carry_dealers(s, t, trigger, pending, e, words)?;
        } else if t.can(Capability::NamesAttacked) && trigger.records_defending_player() {
            attacked::carry(s, a, pending)?;
        } else if trigger.batched {
            if trigger.event.is_discard() {
                batches::carry_discarded(s, t, trigger, pending, e, words)?;
            } else if trigger.names_damaged_players() {
                batches::carry_damaged(s, a, pending, e)?;
            } else {
                counters::carry_kind(s, a, pending, e)?;
            }
        } else if trigger.names_dealer() {
            damage::carry_dealer(s, a, pending, e)?;
        } else if trigger.reads_targets_of_a_cast() {
            spell_targets::carry(s, a, pending)?;
        } else if trigger.event == TriggerEvent::BlocksOrBecomesBlockedOnce {
            blocked::carry_opposing(s, t, trigger, pending, e, words)?;
        } else if let TriggerEvent::BlocksOrBecomesBlocked { .. } = trigger.event {
            blocked::carry_subject(s, a, pending, e)?;
        }
    }
    Ok(holds)
}

/// Matches and queues the occurrences of a trigger for a single object or event.
/// A grant supplies its own word map.
pub(super) fn fire_through<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    trigger: &Trigger,
    of: AbilityRef<L, TriggeredAbility>,
    e: &MatchedEvent<L>,
    words: Option<Words>,
) -> Result<(), Full> {
    fire_granted(s, t, trigger, of, e, words, None)
}

/// [`fire_through`] for an ability that names `granter`, the permanent that granted it
/// ([`vellum_card::Objects::Granter`]), which the trigger keeps as its object.
pub(super) fn fire_granted<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    trigger: &Trigger,
    mut of: AbilityRef<L, TriggeredAbility>,
    e: &MatchedEvent<L>,
    words: Option<Words>,
    granter: Option<ObjectRef<L>>,
) -> Result<(), Full> {
    if let &MatchedEvent::Attack { player, attackers } = e
        && attack::each_attacker(trigger)
        && attackers.one_per_stack().sole().is_none()
    {
        return attack::fire_each(s, t, trigger, of, (player, attackers), words, granter);
    }
    if let &MatchedEvent::Tokens { controller, tokens } = e
        && trigger.event == TriggerEvent::CreatesTokenEach
        && tokens.one_per_stack().sole().is_none()
    {
        return batches::fire_each_token(s, t, trigger, of, (controller, tokens), words, granter);
    }
    if let Some(info) = fires(s, t, trigger, &mut of, e, words)?
        && !times::entering_is_silent(s, t, trigger, &of, e)
    {
        fire_matched(s, t, trigger, of, e, info, words, granter)?;
    }
    Ok(())
}

/// Finishes queueing a trigger whose event matched with `info`, applying first-time and
/// once-each-turn limits, intervening "if", carrying, and additional trigger effects.
#[allow(
    clippy::too_many_arguments,
    reason = "trigger matching state and context"
)]
pub(super) fn fire_matched<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    trigger: &Trigger,
    mut of: AbilityRef<L, TriggeredAbility>,
    e: &MatchedEvent<L>,
    mut info: TriggerInfo<L>,
    words: Option<Words>,
    granter: Option<ObjectRef<L>>,
) -> Result<(), Full> {
    {
        info.object = spell_targets::triggered_object(s, t, trigger, &of, granter.or(info.object));
        times::note_entering(t, &mut of, trigger, e);
        let mut pending = PendingTrigger {
            of,
            info,
            words: None,
            batch: Default::default(),
        };
        if L::Multiplicity::SUPPORTED
            && let Some(share) = batches::token_share(trigger, e, pending.info.amount)
        {
            pending.info.amount = share;
        }
        let a = ability(t, &of);
        // "For the first time each turn", decided before the intervening "if", and triggering
        // once however many occurrences the event holds.
        let first = t.can(Capability::AbilityUsedThisTurn)
            && a.limit() == crate::card::Limit::FirstTimeEachTurn;
        if first && !limits::first_time(s, t, &of, e)? {
            return Ok(());
        }
        // "Do this only once each turn": not once its controller has taken the action.
        if t.can(Capability::AbilityUsedThisTurn)
            && a.limit() == crate::card::Limit::DoOnceEachTurn
            && !limits::action_not_taken(s, &of)
        {
            return Ok(());
        }
        let token_each =
            (trigger.event == TriggerEvent::CreatesTokenEach).then(|| pending.info.amount.to_u64());
        if token_each.is_some() {
            pending.info.amount = L::Count::ZERO;
        }
        if holds_carrying(s, t, trigger, &mut pending, e, words)? {
            // "This ability triggers only once each turn", or twice: once it has triggered so
            // often this turn, no later event, no further occurrence in this one and no
            // additional time another effect gives it (see CR 603.2d) triggers it.
            let limited = t.can(Capability::AbilityUsedThisTurn)
                && (a.limit().most_triggers().is_some() || a.limit() == crate::card::Limit::Once);
            let again = times::additional(s, t, &of, || times::Caused::by(s, trigger, e));
            if L::Batch::SUPPORTED && t.batches() {
                let Some(mut batch) = times::batch(s, t, trigger, of.source, e) else {
                    return Ok(());
                };
                if let Some(each) = token_each {
                    let Some(scaled) = batches::for_each_token(s, of.source, batch, each) else {
                        return Ok(());
                    };
                    batch = scaled;
                }
                pending.batch = batch;
                let rounds = if limited {
                    within_limit(s, t, &mut pending, a.limit(), again + 1)?
                } else {
                    if first {
                        pending.batch = times::once_each_turn(s, of.source, pending.batch);
                    }
                    again + 1
                };
                if rounds == 0 {
                    return Ok(());
                }
                if let Some(words) = words {
                    pending.words = Some(s.capture_ability_words(words)?);
                }
                // A sacrifice that replaces damage of the same time takes the triggers of the
                // permanents sacrificed with them, so theirs on damage stay apart.
                let merge_alike = crate::stack::batch::ignores_its_source(t, a)
                    && !(L::Batch::SUPPORTED
                        && trigger.event.is_damage()
                        && crate::replacement::run_asks::sacrifices_for_damage(s, t));
                for _ in 0..rounds {
                    caused::queue_batch(s, t, trigger, pending, merge_alike)?;
                }
            } else {
                let mut times = token_each.unwrap_or_else(|| u64::from(times(s, t, trigger, e)));
                if first {
                    times = times.min(1);
                }
                times *= again + 1;
                if limited && times != 0 {
                    times = within_limit(s, t, &mut pending, a.limit(), times)?;
                }
                if let Some(words) = words
                    && times != 0
                {
                    pending.words = Some(s.capture_ability_words(words)?);
                }
                for _ in 0..times {
                    queue(s, t, pending)?;
                }
            }
        }
    }
    Ok(())
}
