//! The events that trigger matching classifies only in a game whose cards listen to them
//! ([`crate::replacement::event::Listens::SECONDARY`]): a permanent becoming tapped or untapped, a player gaining life,
//! counters put on an object, a player getting counters, a player rolling a die and a player winning a
//! coin flip.
//!
//! Implements: none. The trigger module declares the rules of trigger events (CR 603.2).

use vellum_kernel::Number as _;
use vellum_kernel::memos::Met;

use super::{match_delayed_event, match_kind};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::replacement::event::{Event, EventKind, MatchedEvent};
use crate::state::State;
use crate::table::GameTable;

/// Matches `e`, an event [`Event::matched`] classifies as nothing, against the listeners of
/// the kind [`Event::matched_secondary`] classifies it as, if any ability of the game listens
/// to that kind, as [`super::match_event`] matches the events it classifies itself. Out of
/// line: only a game with an ability that listens to one of those kinds calls it.
#[cold]
#[inline(never)]
pub(super) fn secondary<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    e: &Event<L>,
) -> Result<(), Full> {
    if let &Event::Tap { object, .. } = e
        && t.listens_anywhere().hears(EventKind::TappedTogether)
    {
        super::batches::tapped_together(s, t, object)?;
    }
    if let &Event::LifeLoss { player, amount } = e
        && t.listens_anywhere().hears(EventKind::LifeLostExactly)
    {
        super::batches::lost_together(s, t, player, amount)?;
    }
    if let Some(m) = e.matched_secondary()
        && t.listens_anywhere().hears(m.kind())
    {
        match_kind(s, t, &m)?;
        // "Whenever you gain life this turn" waits in the state (see CR 603.7).
        if !s.delayed().is_empty() {
            match_delayed_event(s, t, &m)?;
        }
        if let MatchedEvent::CountersPut {
            object,
            kind,
            count,
            by,
        } = m
        {
            let placed = [Some((object, kind, count, by))];
            crate::zones::counters::note_put(s, t, &placed)?;
        }
        // Noted once the triggers are matched, so that one that asks for the first time finds only
        // an earlier tap ([`vellum_card::Condition::FirstTimeTappedThisTurn`]).
        if let MatchedEvent::Tapped { object, .. } = m
            && t.tallies().met().contains(&Met::BecameTapped)
        {
            s.note_tapped(t, object.slot)?;
        }
    }
    Ok(())
}

/// Matches `player` losing `amount` life to damage against the "whenever a player loses life"
/// triggers. Damage is not an [`Event::LifeLoss`], so the damage rules call this for the life
/// it made a player lose, in a game whose abilities listen for it.
#[cold]
#[inline(never)]
pub(crate) fn life_lost<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    player: Seat,
    amount: L::Life,
) -> Result<(), Full> {
    if t.listens_anywhere().hears(EventKind::LifeLost) {
        match_kind(s, t, &MatchedEvent::LifeLost { player, amount })?;
    }
    if t.listens_anywhere().hears(EventKind::LifeLostExactly) {
        super::batches::lost_together(s, t, player, amount)?;
    }
    Ok(())
}

/// Matches `player` losing `amount` life because of the resolving spell or ability that `by`
/// controls, which no damage dealt, against the abilities on a spell or ability causing that
/// ([`vellum_card::Exact::LifeLostToEffect`]). The loss itself is matched apart.
#[cold]
#[inline(never)]
pub(crate) fn life_lost_to_effect<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    player: Seat,
    amount: L::Life,
    by: Seat,
) -> Result<(), Full> {
    match_kind(s, t, &MatchedEvent::LifeLostToEffect { player, amount, by })
}

/// Matches what `player` lost in all to the damage that several sources dealt at once, which the
/// "whenever a player loses life" triggers saw source by source, against the abilities that ask
/// who lost exactly so much.
#[cold]
#[inline(never)]
pub(crate) fn life_lost_in_all<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    player: Seat,
    amount: i64,
) -> Result<(), Full> {
    let amount = L::Life::try_from_i64(amount).ok_or(Full::here())?;
    super::batches::lost_together(s, t, player, amount)
}
