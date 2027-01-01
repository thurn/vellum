//! Recording that an ability triggered: whether its intervening "if" holds, how many times it
//! triggers, and its place among the triggers waiting for the stack.
//!
//! Implements: none. The trigger module declares the rules of triggered abilities.

use vellum_kernel::stacks::TriggerBatch as _;

use super::{Capability, Full, GameTable, Layout, PendingTrigger, State, ability, limits, times};

/// Records a triggered ability, if its intervening "if" holds now ([CR 603.4]): "When the trigger
/// event occurs, the ability checks whether the stated condition is true. The ability triggers only
/// if it is; otherwise it does nothing." It triggers as many times as the effects in force say
/// ([`times::additional`]). An ability that triggers only once each turn, or says "Do this only
/// once each turn", is also held to its limit ([`within_limit`]), as every dies, leaves and
/// sacrifice trigger is matched before the event and comes here.
///
/// [CR 603.4]: https://yawgatog.com/resources/magic-rules/#R6034
#[inline]
pub(crate) fn enqueue<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    pending: PendingTrigger<L>,
) -> Result<(), Full> {
    enqueue_caused(s, t, pending, times::Caused::Otherwise)
}

/// [`enqueue`] for an ability that `caused` made trigger, which an effect that has it trigger
/// an additional time may ask.
pub(super) fn enqueue_caused<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    mut pending: PendingTrigger<L>,
    caused: times::Caused<L>,
) -> Result<(), Full> {
    let a = ability(t, &pending.of);
    if !crate::interpret::condition_holds(s, t, &pending, a) {
        return Ok(());
    }
    let mut times = times::additional(s, t, &pending.of, || caused) + 1;
    if t.can(Capability::AbilityUsedThisTurn) && a.limit() != crate::card::Limit::None {
        times = within_limit(s, t, &mut pending, a.limit(), times)?;
    }
    for _ in 0..times {
        queue(s, t, pending)?;
    }
    Ok(())
}

/// [`enqueue`] for an ability that a player drawing a card made trigger
/// ([`vellum_card::TriggerCause::CardDrawn`]).
pub(crate) fn enqueue_drawn<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    pending: PendingTrigger<L>,
) -> Result<(), Full> {
    enqueue_caused(s, t, pending, times::Caused::Drew)
}

/// [`enqueue`] for a delayed triggered ability, or a reflexive one, which follows the same rules (see
/// CR 603.12): no permanent has it, so nothing makes "a triggered ability of" one trigger again.
pub(crate) fn enqueue_reflexive<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    pending: PendingTrigger<L>,
) -> Result<(), Full> {
    if !crate::interpret::condition_holds(s, t, &pending, ability(t, &pending.of)) {
        return Ok(());
    }
    queue(s, t, pending)
}

/// How many of the `times` that the ability `pending` is of would trigger it still may this turn
/// under its `limit`, recording them if it "triggers only once each turn" or twice, and then
/// cutting its batch to one trigger for each member of its source's stack, however many
/// permanents left at once.
#[cold]
#[inline(never)]
pub(super) fn within_limit<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    pending: &mut PendingTrigger<L>,
    limit: crate::card::Limit,
    times: u64,
) -> Result<u64, Full> {
    if let Some(most) = limit.most_triggers() {
        return if L::Batch::SUPPORTED && t.batches() {
            limits::claim_batch(s, t, &pending.of, most, (&mut pending.batch, times))
        } else {
            limits::claim(s, t, &pending.of, most, times)
        };
    }
    if limit == crate::card::Limit::Once {
        return if L::Batch::SUPPORTED && t.batches() {
            limits::claim_once_batch(s, &pending.of, (&mut pending.batch, times))
        } else {
            limits::claim_once(s, &pending.of, times)
        };
    }
    let refused =
        limit == crate::card::Limit::DoOnceEachTurn && !limits::action_not_taken(s, &pending.of);
    Ok(if refused { 0 } else { times })
}

/// Notes on a trigger of an ability that asks how many times it has resolved this turn the number
/// of times so far. Every trigger that a permanent's ability queues passes here first.
#[inline]
pub(super) fn note_resolutions<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    pending: &mut PendingTrigger<L>,
) {
    if t.can(Capability::CountsResolutions)
        && let Some(source) = pending.of.source
        && ability(t, &pending.of).counts_resolutions()
    {
        pending.info.amount = s.resolutions(source.slot, pending.of.ability.number());
    }
}

/// Queues a triggered ability waiting for the stack (see CR 603.3). In a game whose table has no
/// batches ([`GameTable::without_batches`]), each trigger waits apart even where the layout could
/// merge identical ones, so that the game asks the same questions in both layouts.
#[inline]
pub(crate) fn queue<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    mut pending: PendingTrigger<L>,
) -> Result<(), Full> {
    if t.can(Capability::AbilityTriggers) {
        return super::caused::queue_heard(s, t, pending, false);
    }
    note_resolutions(s, t, &mut pending);
    if L::Batch::SUPPORTED && !t.batches() {
        return s.queue_trigger_apart(pending);
    }
    s.queue_trigger(pending)
}
