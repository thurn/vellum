//! Counters that the controller of a spell or ability picks as it resolves, by the object they
//! are on and by their kind, to move them or to put more like them.
//!
//! Implements: none. The questions, moves and counters follow see CR 608.2d and see CR 122.5.

use vellum_card::{Objects, Players, Prompt, Purpose};
use vellum_kernel::Number as _;
use vellum_kernel::reference::Permanent;

use super::together::{Together, listened};
use super::{Putter, any};
use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::interpret::{Outcome, Run, choices};
use crate::layout::Layout;
use crate::replacement::event::CounterAction;
use crate::state::CounterKind;
use crate::zones::tokens::stack::split_one;

/// `permanent` alone, taken off its stack of like tokens: one token gets the counters.
fn apart<L: Layout>(
    run: &mut Run<'_, '_, L>,
    permanent: Permanent<L>,
) -> Result<Permanent<L>, Full> {
    let game = run.game();
    let slot = split_one(game.state, game.sink, permanent.slot())?;
    Ok(game.state.permanent_at(slot).unwrap_or(permanent))
}

/// Whether the permanent in `slot` can be given a counter of `kind`.
fn can_get<L: Layout>(run: &mut Run<'_, '_, L>, slot: L::Slot, kind: CounterKind) -> bool {
    let game = run.game();
    !crate::continuous::rule_change::permanent_cant_get_counters(game.state, game.table, slot, kind)
}

/// The first permanent that `objects` names.
fn first<L: Layout>(run: &mut Run<'_, '_, L>, objects: Objects) -> Option<Permanent<L>> {
    let mut named = run.permanents(objects);
    run.state().next_permanent(&mut named)
}

/// [`CounterChoice::MoveChosenCounters`](vellum_card::CounterChoice::MoveChosenCounters):
/// "Move a counter from [from] onto [to]" with `one`, else any number of them (see CR 122.5 and
/// see CR 608.2d).
#[cold]
#[inline(never)]
pub(crate) fn move_chosen<L: Layout>(
    run: &mut Run<'_, '_, L>,
    from: Objects,
    to: Objects,
    one: bool,
) -> Result<Outcome<L>, Stop> {
    let Some(you) = run.one(Players::You) else {
        return Ok(Outcome::NOTHING);
    };
    let Some(onto) = first(run, to) else {
        return Ok(Outcome::NOTHING);
    };
    // "That creature" is one token of a stack, and the others of it may still give counters.
    let onto = apart(run, onto)?;
    // A counter can't move onto the object it is on (see CR 122.5).
    let mut sources = run.permanents(from).slots();
    sources.remove(onto.slot());
    let movable: Vec<CounterKind> = (CounterKind::ALL.iter().copied())
        .filter(|&kind| can_get(run, onto.slot(), kind))
        .collect();
    // Each source, kind and number of counters chosen so far.
    let mut taken: Vec<(L::Slot, CounterKind, u64)> = Vec::new();
    let left = |run: &mut Run<'_, '_, L>, taken: &[(L::Slot, CounterKind, u64)], slot: L::Slot| {
        let state = run.state();
        (movable.iter().copied())
            .filter(|&kind| {
                let chosen = (taken.iter())
                    .find(|&&(from, of, _)| from == slot && of == kind)
                    .map_or(0, |&(.., n)| n);
                any::on(state, slot, Some(kind)) > chosen
            })
            .collect::<Vec<_>>()
    };
    loop {
        let mut available = Bitboard::EMPTY;
        for slot in sources.one_per_stack().sorted(|slot| slot) {
            if !left(run, &taken, slot).is_empty() {
                available.insert(slot);
            }
        }
        if available.is_empty() {
            break;
        }
        let prompt = Prompt::new(Purpose::Choose);
        let (game, resolution) = run.resolving();
        let picked = if !one {
            match choices::pick_or_end(game, resolution, you, available, prompt)? {
                Some(picked) => picked,
                None => break,
            }
        } else if let Some(only) = available.one_per_stack().sole() {
            only
        } else {
            choices::pick(game, resolution, you, available, prompt)?
        };
        let slot = split_one(game.state, game.sink, picked)?;
        sources.insert(slot);
        let kinds = left(run, &taken, slot);
        let question = any::asking(
            you,
            kinds.iter().copied(),
            false,
            Prompt::move_counter_kind(),
        )?;
        let kind = match question {
            Some(question) => {
                let question = question.about(Bitboard::single(slot));
                let (game, resolution) = run.resolving();
                let answer = resolution.answer(game, &question)?;
                any::answered(question.candidates.option(answer))
            }
            // One kind is no choice.
            None => kinds.first().copied(),
        };
        let Some(kind) = kind else {
            break;
        };
        match (taken.iter_mut()).find(|(from, of, _)| *from == slot && *of == kind) {
            Some((.., n)) => *n += 1,
            None => taken.push((slot, kind, 1)),
        }
        if one {
            break;
        }
    }
    // They all leave their sources, and then arrive at once.
    let mut moved = Vec::new();
    for (slot, kind, n) in taken {
        let game = run.game();
        let Some(source) = game.state.permanent_at(slot) else {
            continue;
        };
        let before = any::on(game.state, slot, Some(kind));
        let n = L::Count::try_from_u64(n).ok_or_else(Full::here)?;
        super::remove(game, source, kind, n, Some(you))?;
        let removed = before.saturating_sub(any::on(game.state, slot, Some(kind)));
        moved.extend((0..removed).map(|_| (onto.slot(), kind)));
    }
    let put = put_together(run, you, &moved)?;
    if put == 0 {
        return Ok(Outcome::NOTHING);
    }
    let put = L::Count::try_from_u64(put).ok_or_else(Full::here)?;
    Ok(Outcome::of_count(Bitboard::single(onto.slot()), put))
}

/// Puts one counter for each of `placed` on its permanent, all at one time (see CR 122.6), and
/// returns how many were put.
fn put_together<L: Layout>(
    run: &mut Run<'_, '_, L>,
    you: Seat,
    placed: &[(L::Slot, CounterKind)],
) -> Result<u64, Full> {
    // Like counters on one permanent go on as one number, which is what replacements read.
    let mut shares: Vec<(L::Slot, CounterKind, u64)> = Vec::new();
    for &(slot, kind) in placed {
        match (shares.iter_mut()).find(|(on, of, _)| *on == slot && *of == kind) {
            Some((.., n)) => *n += 1,
            None => shares.push((slot, kind, 1)),
        }
    }
    let by = Putter::effect(you);
    let game = run.game();
    let mut together = listened(game.table).then(|| Together::new(by));
    let mut put = 0;
    for (slot, kind, n) in shares {
        let Some(permanent) = game.state.permanent_at(slot) else {
            continue;
        };
        let count = L::Count::try_from_u64(n).ok_or_else(Full::here)?;
        match &mut together {
            Some(together) => {
                together.add(game, permanent, kind, count, CounterAction::Plain)?;
            }
            None => super::add(game, permanent, kind, count, by)?,
        }
        put += n;
    }
    if let Some(together) = together {
        together.finish(game.state, game.table)?;
    }
    Ok(put)
}

/// [`CounterChoice::SpreadChosenKind`](vellum_card::CounterChoice::SpreadChosenKind):
/// "Choose a counter on [from]. Put a counter of that kind on each other [to]" (see CR 608.2d).
/// The counter is chosen first, and only then is it asked which of `to` lack its kind.
#[cold]
#[inline(never)]
pub(crate) fn spread<L: Layout>(
    run: &mut Run<'_, '_, L>,
    from: Objects,
    to: Objects,
    absent_only: bool,
) -> Result<Outcome<L>, Stop> {
    let Some(you) = run.one(Players::You) else {
        return Ok(Outcome::NOTHING);
    };
    let having = run.permanents(from).slots();
    let state = run.state();
    let having = having.filter(|slot| any::on(state, slot, None) > 0);
    if having.is_empty() {
        return Ok(Outcome::NOTHING);
    }
    let (game, resolution) = run.resolving();
    let picked = match having.one_per_stack().sole() {
        Some(only) => only,
        None => choices::pick(game, resolution, you, having, Prompt::new(Purpose::Choose))?,
    };
    // One token of a stack is chosen, and the others of it are "other" creatures.
    let chosen = split_one(game.state, game.sink, picked)?;
    let kind = if let Some(only) = any::only_kind(game.state, chosen, None) {
        only
    } else {
        let kinds = any::kinds(game.state, chosen, None);
        let prompt = Prompt::new(Purpose::AddCounterKind);
        let Some(question) = any::asking(you, kinds, false, prompt)? else {
            return Ok(Outcome::NOTHING);
        };
        let question = question.about(Bitboard::single(chosen));
        let answer = resolution.answer(game, &question)?;
        let Some(kind) = any::answered(question.candidates.option(answer)) else {
            return Ok(Outcome::NOTHING);
        };
        kind
    };
    let mut onto = run.permanents(to).slots();
    onto.remove(chosen);
    let mut placed = Vec::new();
    for slot in onto.one_per_stack().sorted(|slot| slot) {
        if absent_only && any::on(run.state(), slot, Some(kind)) > 0 {
            continue;
        }
        if can_get(run, slot, kind) {
            placed.push((slot, kind));
        }
    }
    let put = u32::try_from(put_together(run, you, &placed)?).map_err(|_| Full::here())?;
    let given = (placed.iter()).fold(Bitboard::EMPTY, |mut all, &(slot, _)| {
        all.insert(slot);
        all
    });
    Ok(Outcome::of(given, put)?)
}

/// [`CounterChoice::SubstituteEachKind`](vellum_card::CounterChoice::SubstituteEachKind):
/// "For each kind of counter on [among], you may put your choice of [an `instead` counter] or a
/// counter of that kind on [onto]" (see CR 608.2d). The kinds are read once, as this applies.
#[cold]
#[inline(never)]
pub(crate) fn substitute<L: Layout>(
    run: &mut Run<'_, '_, L>,
    among: Objects,
    onto: Objects,
    instead: CounterKind,
) -> Result<Outcome<L>, Stop> {
    let Some(you) = run.one(Players::You) else {
        return Ok(Outcome::NOTHING);
    };
    let Some(onto) = first(run, onto) else {
        return Ok(Outcome::NOTHING);
    };
    let onto = apart(run, onto)?.slot();
    let having = run.permanents(among).slots();
    let state = run.state();
    let kinds: Vec<CounterKind> = (CounterKind::ALL.iter().copied())
        .filter(|&kind| {
            having
                .one_per_stack()
                .sum(|slot| any::on(state, slot, Some(kind)))
                > 0
        })
        .collect();
    let mut placed = Vec::new();
    for kind in kinds {
        let mut offered = vec![instead];
        if kind != instead {
            offered.push(kind);
        }
        offered.retain(|&kind| can_get(run, onto, kind));
        // With nothing to put there is only the choice to decline, which is no question.
        if offered.is_empty() {
            continue;
        }
        let prompt = Prompt::new(Purpose::AddCounterKind);
        let Some(question) = any::asking(you, offered.into_iter(), true, prompt)? else {
            continue;
        };
        let question = question.about(Bitboard::single(onto));
        let (game, resolution) = run.resolving();
        let answer = resolution.answer(game, &question)?;
        if let Some(chosen) = any::answered(question.candidates.option(answer)) {
            placed.push((onto, chosen));
        }
    }
    let put = put_together(run, you, &placed)?;
    let put = L::Count::try_from_u64(put).ok_or_else(Full::here)?;
    Ok(Outcome::of_count(Bitboard::single(onto), put))
}
