//! Counters removed one pick at a time, which are one removal from each permanent once the
//! player is done: "remove any number of +1/+1 counters from among creatures you control".
//!
//! Implements: none. The counters module declares CR 122.

use vellum_card::{CounterKind, Objects, Players, Prompt, Purpose};

use super::any::{answered, on, only_kind, question};
use super::removal;
use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::fixed::Full;
use crate::game::Game;
use crate::ids::Seat;
use crate::interpret::{Outcome, Run, choices};
use crate::layout::{Layout, Number as _};
use crate::replacement::event;
use crate::replacement::event::Event;
use crate::state::ObjectRef;

/// Takes `n` counters of `kind` from `object` as `player` picks them: they are gone at once, for
/// the next pick and for what the players see, and abilities hear of them at [`announce`].
pub(crate) fn hold<L: Layout>(
    game: &mut Game<'_, L>,
    object: ObjectRef<L>,
    kind: CounterKind,
    n: u64,
    player: Seat,
) -> Result<(), Full> {
    let n = L::Count::try_from_u64(n).ok_or(Full::here())?;
    let Some(e) = removal::take(game, object, kind, n, Some(player))? else {
        return Ok(());
    };
    let &Event::CountersRemoved { object, amount, .. } = &e else {
        unreachable!("a removal of counters");
    };
    if game.state.is_derived_stale() {
        event::refresh_before_triggers(game.state, game.table, game.sink)?;
    }
    game.sink.push(e);
    game.state
        .hold_removed_counters(object.slot, kind, amount)?;
    crate::continuous::bound::settle_without_counters(
        game.state,
        game.table,
        game.sink,
        object.slot,
        kind,
    )
}

/// Has abilities hear of the counters that [`hold`] took, one removal from each permanent of each
/// kind: "An ability triggers only once each time its trigger event occurs" (see [CR 603.2c]).
///
/// [CR 603.2c]: https://yawgatog.com/resources/magic-rules/#R6032c
pub(crate) fn announce<L: Layout>(game: &mut Game<'_, L>, player: Seat) -> Result<(), Full> {
    while let Some((object, kind, amount)) = game.state.take_held_removal() {
        let e = Event::CountersRemoved {
            object,
            kind,
            amount,
            by: Some(player),
        };
        crate::stack::trigger::match_event(game.state, game.table, &e)?;
    }
    Ok(())
}

/// [`CounterChoice::RemoveAnyCountersAmong`](vellum_card::CounterChoice::RemoveAnyCountersAmong):
/// the controller picks a permanent of `among` with a counter of `kind` and one is removed,
/// until they choose Done or none is left (see CR 608.2d above). The outcome is the counters
/// removed.
#[cold]
#[inline(never)]
pub(crate) fn remove_among_instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    among: Objects,
    kind: CounterKind,
) -> Result<Outcome<L>, Stop> {
    let Some(player) = run.one(Players::You) else {
        return Ok(Outcome::NOTHING);
    };
    let mut removed = 0;
    loop {
        let permanents = run.permanents(among);
        let s = run.state();
        let with = (permanents.slots()).filter(|slot| on(s, slot, Some(kind)) > 0);
        if with.is_empty() {
            break;
        }
        let (game, resolution) = run.resolving();
        let prompt = Prompt::remove_counter_each(kind);
        let Some(slot) = choices::pick_or_end(game, resolution, player, with, prompt)? else {
            break;
        };
        let object = game.state.object_ref(slot);
        hold(game, object, kind, 1, player)?;
        removed += 1;
    }
    announce(run.game(), player)?;
    Ok(Outcome::of(Bitboard::EMPTY, removed)?)
}

/// [`CounterChoice::RemoveUpToAmong`](vellum_card::CounterChoice::RemoveUpToAmong):
/// Stop after at most max removals and report the actual total. Reuses
/// [`Purpose::RemoveCountersAmong`] with Done available at zero, removing only `kind` counters
/// and allowing several removals from one object (see CR 608.2d).
#[cold]
#[inline(never)]
pub(crate) fn remove_up_to_among_instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    among: Objects,
    kind: CounterKind,
    max: u8,
) -> Result<Outcome<L>, Stop> {
    if max == 0 {
        return Ok(Outcome::NOTHING);
    }
    let Some(player) = run.one(Players::You) else {
        return Ok(Outcome::NOTHING);
    };
    let limit = u64::from(max);
    let mut removed = 0u64;
    while removed < limit {
        let permanents = run.permanents(among);
        let s = run.state();
        let with = permanents
            .slots()
            .filter(|slot| on(s, slot, Some(kind)) > 0);
        if with.is_empty() {
            break;
        }
        let (game, resolution) = run.resolving();
        let prompt = Prompt::new(Purpose::RemoveCountersAmong);
        let Some(slot) = choices::pick_or_end(game, resolution, player, with, prompt)? else {
            break;
        };
        let object = game.state.object_ref(slot);
        let before = on(game.state, slot, Some(kind));
        hold(game, object, kind, 1, player)?;
        let after = if game.state.current(object).is_some() {
            on(game.state, slot, Some(kind))
        } else {
            0
        };
        if after < before {
            removed += before - after;
        } else {
            break;
        }
    }
    announce(run.game(), player)?;
    Ok(Outcome::of_count(
        Bitboard::EMPTY,
        L::Count::try_from_u64(removed).ok_or(Full::here())?,
    ))
}

/// [`CounterChoice::RemoveAnyKindsAmong`](vellum_card::CounterChoice::RemoveAnyKindsAmong):
/// the controller chooses any number of counters across all kinds from permanents of `among`,
/// one at a time, until they choose Done or none is left (see CR 122.1; see CR 608.2d). The outcome
/// is the actual number of counters removed across all objects.
#[cold]
#[inline(never)]
pub(crate) fn remove_any_kinds_among_instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    among: Objects,
) -> Result<Outcome<L>, Stop> {
    let Some(player) = run.one(Players::You) else {
        return Ok(Outcome::NOTHING);
    };
    let mut removed = 0u64;
    loop {
        let permanents = run.permanents(among);
        let s = run.state();
        let with = permanents.slots().filter(|slot| on(s, slot, None) > 0);
        if with.is_empty() {
            break;
        }
        let (slot, chosen) = if let Some(only) = s.each_token(with).sole() {
            let (game, resolution) = run.resolving();
            let Some(d) = question(game.state, player, only, None, true)? else {
                break;
            };
            let answer = resolution.answer(game, &d)?;
            let Some(kind) = answered(d.candidates.option(answer)) else {
                break;
            };
            (only, kind)
        } else {
            let (game, resolution) = run.resolving();
            let prompt = Prompt::remove_all_counters_each();
            let Some(slot) = choices::pick_or_end(game, resolution, player, with, prompt)? else {
                break;
            };
            let kind = if let Some(only) = only_kind(game.state, slot, None) {
                only
            } else {
                let Some(d) = question(game.state, player, slot, None, false)? else {
                    continue;
                };
                let answer = resolution.answer(game, &d)?;
                let Some(kind) = answered(d.candidates.option(answer)) else {
                    continue;
                };
                kind
            };
            (slot, kind)
        };
        let game = run.game();
        let object = game.state.object_ref(slot);
        let before = on(game.state, slot, Some(chosen));
        hold(game, object, chosen, 1, player)?;
        if game.state.current(object).is_none() {
            if before > 0 {
                removed += 1;
            }
            continue;
        }
        let after = on(game.state, slot, Some(chosen));
        if after < before {
            removed += before - after;
        } else {
            // Stop if nothing was removed so an automated choice cannot loop forever.
            break;
        }
    }
    announce(run.game(), player)?;
    Ok(Outcome::of_count(
        Bitboard::EMPTY,
        L::Count::try_from_u64(removed).ok_or(Full::here())?,
    ))
}
