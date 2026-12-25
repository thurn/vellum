//! "One or more" triggers on what the engine does to one object at a time.
//!
//! Permanents becoming tapped ([`crate::card::TriggerEvent::BecomesTapped`] with `batched`) and
//! creatures being dealt excess noncombat damage
//! ([`crate::card::TriggerEvent::DealtExcessNoncombatDamage`]) are matched as each one is, and an
//! ability that already triggered on the event is passed over ([`match_once`]). So are players
//! who each lose exactly so much life ([`crate::card::TriggerEvent::LosesExactLife`]).
//!
//! Batched discard triggers ([`crate::card::TriggerEvent::Discards`] with `batched`):
//! "Whenever you discard one or more cards". Raised once per discarding player per
//! instruction, cost payment or cleanup step, after the cards have moved and the per-card
//! discard events have settled.
//!
//! It also holds the opposite, an ability that triggers for each of several tokens created
//! together ([`fire_each_token`]).
//!
//! Implements: none. The trigger module declares the rules of trigger events (CR 603.2).

use super::{fire_through, fires, match_kind, visit_kind};
use crate::bitboard::Bitboard;
use crate::card::{Trigger, Words};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::replacement::event::MatchedEvent;
use crate::state::{AbilityRef, ObjectRef, State, TriggeredAbility};
use crate::table::GameTable;
use vellum_kernel::stacks::TriggerBatch as _;
use vellum_kernel::{Number as _, UnsignedNumber as _};

/// Matches `player` discarding `count` cards as one batch against the batched discard
/// triggers of the game. Callers test first that a card of the game listens for batched
/// discards (`EventKind::DiscardBatch`) and that `count > 0`, so a game without one pays
/// that test alone.
#[cold]
#[inline(never)]
pub(crate) fn discard_batch<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    player: Seat,
    count: u32,
) -> Result<(), Full> {
    if count == 0 {
        return Ok(());
    }
    let count = L::Count::try_from_u64(u64::from(count)).ok_or(Full::here())?;
    match_kind(s, t, &MatchedEvent::DiscardBatch { player, count })
}

/// Matches `object`, which just became tapped, against the abilities that trigger when "one or
/// more" permanents become tapped. One tapped by itself is an event of its own, whatever else
/// the event in progress has tapped.
#[cold]
#[inline(never)]
pub(super) fn tapped_together<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    object: ObjectRef<L>,
) -> Result<(), Full> {
    let e = MatchedEvent::TappedTogether { object };
    if s.taps_together() {
        match_once(s, t, &e)
    } else {
        match_kind(s, t, &e)
    }
}

/// Matches `player` losing `amount` life against the abilities that trigger when "one or more"
/// players each lose exactly so much, as part of the event in progress. While several sources
/// deal damage at once, what each takes is part of a total that is matched after all of it
/// ([`State::set_losses_summed`]).
#[cold]
#[inline(never)]
pub(super) fn lost_together<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    player: Seat,
    amount: L::Life,
) -> Result<(), Full> {
    if s.losses_summed() {
        return Ok(());
    }
    match_once(s, t, &MatchedEvent::LifeLostExactly { player, amount })
}

/// Matches the creature `object`, just dealt `amount` excess noncombat damage, against the
/// abilities that trigger when "one or more" creatures (batched, once per damage event) or "a
/// creature" (unbatched, once per creature) is dealt excess noncombat damage.
#[cold]
#[inline(never)]
pub(crate) fn dealt_excess<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    object: ObjectRef<L>,
    amount: L::Count,
) -> Result<(), Full> {
    let e = MatchedEvent::ExcessDamage { object, amount };
    let mut visited = Vec::new();
    visit_kind(s, t, e.kind(), &mut |s, trigger, of, words| {
        if trigger.batched {
            visited.push(of);
            let alike = visited.iter().filter(|&seen| *seen == of).count();
            if s.fired_together(&of) >= alike
                || fires(s, t, trigger, &mut of.clone(), &e, words)?.is_none()
            {
                return Ok(());
            }
            s.note_fired_together(of)?;
            fire_through(s, t, trigger, of, &e, words)
        } else {
            fire_through(s, t, trigger, of, &e, words)
        }
    })
}

/// Matches `e`, a part of the event in progress, against the abilities that listen to it and have
/// not triggered on that event yet, and notes those that trigger now (see [CR 603.2c]): "An
/// ability triggers only once each time its trigger event occurs."
///
/// Two abilities that nothing tells apart, such as those of two like emblems, are counted: the
/// second of them is passed over once two of them have triggered.
///
/// [CR 603.2c]: https://yawgatog.com/resources/magic-rules/#R6032c
fn match_once<L: Layout>(s: &mut State<L>, t: &GameTable, e: &MatchedEvent<L>) -> Result<(), Full> {
    let mut visited = Vec::new();
    visit_kind(s, t, e.kind(), &mut |s, trigger, of, words| {
        visited.push(of);
        let alike = visited.iter().filter(|&seen| *seen == of).count();
        if s.fired_together(&of) >= alike
            || fires(s, t, trigger, &mut of.clone(), e, words)?.is_none()
        {
            return Ok(());
        }
        s.note_fired_together(of)?;
        fire_through(s, t, trigger, of, e, words)
    })
}

/// Matches each of the `tokens` that `controller` created together by itself, for an ability that
/// triggers "whenever you create a token" (see [CR 603.2c]): "However, it can trigger repeatedly
/// if one event contains multiple occurrences."
///
/// [CR 603.2c]: https://yawgatog.com/resources/magic-rules/#R6032c
#[cold]
#[inline(never)]
pub(super) fn fire_each_token<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    trigger: &Trigger,
    of: AbilityRef<L, TriggeredAbility>,
    (controller, tokens): (Seat, Bitboard<L::Slot>),
    words: Option<Words>,
    granter: Option<ObjectRef<L>>,
) -> Result<(), Full> {
    for index in 0..s.battlefield().len() {
        let slot = s.battlefield()[index];
        if tokens.contains(slot) {
            let one = MatchedEvent::Tokens {
                controller,
                tokens: Bitboard::single(slot),
            };
            super::fire_granted(s, t, trigger, of, &one, words, granter)?;
        }
    }
    Ok(())
}

/// `batch` once for each of the `each` tokens of the stack created, or `None` when that is no
/// time at all.
#[cold]
#[inline(never)]
pub(super) fn for_each_token<L: Layout>(
    s: &State<L>,
    source: Option<ObjectRef<L>>,
    batch: L::Batch,
    each: u64,
) -> Option<L::Batch> {
    let stacked = (source.filter(|&r| s.is_current(r))).is_some_and(|r| s.multiplicity(r.slot) > 1);
    L::Batch::of(batch.count().saturating_mul(each), stacked)
}

/// The share of `amount` that each token of a stack has in the event, which triggers once for
/// each of them: of the damage that they deal, or of the life that they gain ("that much").
/// `None` when the event is not one of a stack.
#[inline]
pub(super) fn token_share<L: Layout>(
    s: &State<L>,
    e: &MatchedEvent<L>,
    amount: L::Count,
) -> Option<L::Count> {
    if let MatchedEvent::Damage { source, amount, .. } = *e
        && s.is_current(source)
    {
        let tokens = s.multiplicity(source.slot);
        return (tokens > 1)
            .then(|| (amount.to_u64() / tokens).max(1))
            .and_then(L::Count::try_from_u64);
    }
    if let MatchedEvent::LifeGained { events, .. } = *e
        && events.to_u64() > 1
    {
        return L::Count::try_from_u64(amount.to_u64() / events.to_u64());
    }
    None
}
