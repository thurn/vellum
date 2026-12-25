//! "One or more" triggers on what the engine does to one object at a time.
//!
//! Permanents becoming tapped ([`crate::card::TriggerEvent::BecomesTapped`] with `batched`) and
//! creatures being dealt excess noncombat damage
//! ([`crate::card::TriggerEvent::DealtExcessNoncombatDamage`]) are matched as each one is, and an
//! ability that already triggered on the event is passed over ([`match_once`]).
//!
//! Batched discard triggers ([`crate::card::TriggerEvent::Discards`] with `batched`):
//! "Whenever you discard one or more cards". Raised once per discarding player per
//! instruction, cost payment or cleanup step, after the cards have moved and the per-card
//! discard events have settled.
//!
//! Implements: none. The trigger module declares the rules of trigger events (CR 603.2).

use super::{fire_through, fires, match_kind, visit_kind};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::replacement::event::MatchedEvent;
use crate::state::{ObjectRef, State};
use crate::table::GameTable;
use vellum_kernel::Number as _;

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

/// Matches the creature `object`, just dealt excess noncombat damage, against the abilities that
/// trigger when "one or more" creatures are.
#[cold]
#[inline(never)]
pub(crate) fn dealt_excess<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    object: ObjectRef<L>,
) -> Result<(), Full> {
    match_once(s, t, &MatchedEvent::ExcessDamage { object })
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
