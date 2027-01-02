//! Several counters moved at once from one permanent onto another: one of each kind the second
//! has none of, those a player chooses one at a time, or all of them.
//!
//! What moving a counter is, and when it can't be done, is on [`super::move_one`] (see CR 122.5).
//! Every counter is chosen before the first one moves, so that the counters of one kind are put
//! on the second permanent together, and a replacement effect of counters applies to them once.
//!
//! Implements: none. Moves counters as its parent module does (see CR 122.5).

use vellum_card::{Amount, Objects, Players};
use vellum_kernel::reference::Permanent;
use vellum_kernel::stacks::TokenMultiplicity as _;
use vellum_kernel::{Number as _, UnsignedNumber as _};

use super::{Putter, Together, any, listened};
use crate::bitboard::Bitboard;
use crate::card::{Prompt, Purpose, Stop};
use crate::casting::affordable_x_options;
use crate::decision::{Decision, DecisionKind, OPTIONS, Opt};
use crate::fixed::Full;
use crate::interpret::{Outcome, Run, choices};
use crate::layout::Layout;
use crate::replacement::event::CounterAction;
use crate::state::CounterKind;

/// The permanent that `from` names and the one that `to` names, or `None` where counters can't
/// move between them: one is no longer on the battlefield, or both are the same object (see
/// CR 122.5).
fn ends<L: Layout>(
    run: &mut Run<'_, '_, L>,
    from: Objects,
    to: Objects,
) -> Option<(Permanent<L>, Permanent<L>)> {
    let mut sources = run.permanents(from);
    let mut onto = run.permanents(to);
    let source = run.state().next_permanent(&mut sources)?;
    let onto = run.state().next_permanent(&mut onto)?;
    (source.slot() != onto.slot()).then_some((source, onto))
}

/// [`CounterEffect::MoveOneOfEachMissingCounter`](vellum_card::CounterEffect::MoveOneOfEachMissingCounter):
/// "Move a counter of each kind not on [to] from [from] onto [to]". The kinds are those that
/// `from` has and `to` has none of as the instruction is reached. The outcome is the permanent
/// given the counters, and how many moved.
#[cold]
#[inline(never)]
pub(crate) fn one_of_each_missing<L: Layout>(
    run: &mut Run<'_, '_, L>,
    from: Objects,
    to: Objects,
) -> Result<Outcome<L>, Full> {
    let Some((source, onto)) = ends(run, from, to) else {
        return Ok(Outcome::NOTHING);
    };
    let s = run.state();
    let moved: Vec<(CounterKind, u64)> = (CounterKind::ALL.iter())
        .filter(|&&kind| {
            any::on(s, source.slot(), Some(kind)) > 0 && any::on(s, onto.slot(), Some(kind)) == 0
        })
        .map(|&kind| (kind, 1))
        .collect();
    transfer(run, source, onto, &moved)
}

/// The fewest counters that [`some`] may move.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Least {
    /// "Any number of counters", which may be none (see CR 107.1c).
    None,
    /// "One or more counters".
    One,
}

/// [`CounterEffect::MoveSomeCounters`](vellum_card::CounterEffect::MoveSomeCounters): "Move one or more
/// counters from [from] onto [to]". The controller of the spell or ability chooses the counters
/// as the instruction is reached (see CR 608.2d), one at a time by their kind, and may stop after
/// the first ([`Prompt::move_counter_kind`]). A first counter that could only be of one kind is
/// not asked about. The outcome is the permanent given the counters, and how many moved, so "If
/// you do" after it fails when there was no counter to move.
///
/// With [`Least::None`] it is [`CounterChoice::MoveAnyNumber`](vellum_card::CounterChoice::MoveAnyNumber)
/// of counters of every kind, and the player may also stop before the first.
#[cold]
#[inline(never)]
pub(crate) fn some<L: Layout>(
    run: &mut Run<'_, '_, L>,
    from: Objects,
    to: Objects,
    least: Least,
) -> Result<Outcome<L>, Stop> {
    let Some((source, onto)) = ends(run, from, to) else {
        return Ok(Outcome::NOTHING);
    };
    let Some(player) = run.one(Players::You) else {
        return Ok(Outcome::NOTHING);
    };
    let slot = source.slot();
    // Each kind the source has, how many of it are there and how many were chosen.
    let mut kinds: Vec<(CounterKind, u64, u64)> = (CounterKind::ALL.iter())
        .map(|&kind| (kind, any::on(run.state(), slot, Some(kind)), 0))
        .filter(|&(_, there, _)| there > 0)
        .collect();
    let mut must = least == Least::One;
    loop {
        let left = (kinds.iter())
            .filter(|(_, there, chosen)| chosen < there)
            .map(|&(kind, ..)| kind);
        let only = left.clone().next();
        let prompt = Prompt::move_counter_kind();
        let next = match any::asking(player, left, !must, prompt)? {
            Some(question) => {
                let question = question.about(Bitboard::single(slot));
                let (game, resolution) = run.resolving();
                let answer = resolution.answer(game, &question)?;
                any::answered(question.candidates.option(answer))
            }
            // The first counter can be of one kind alone, or no counter is left.
            None => only,
        };
        let Some(next) = next else {
            break;
        };
        for (kind, _, chosen) in &mut kinds {
            if *kind == next {
                *chosen += 1;
            }
        }
        must = false;
    }
    let moved: Vec<(CounterKind, u64)> = (kinds.iter())
        .filter(|&&(_, _, chosen)| chosen > 0)
        .map(|&(kind, _, chosen)| (kind, chosen))
        .collect();
    Ok(transfer(run, source, onto, &moved)?)
}

/// [`KeywordEffect::MoveAllCounters`](vellum_card::KeywordEffect::MoveAllCounters): "Move all
/// counters from [from] onto [to]", every counter of every kind at once and with no choice. A kind
/// that `to` can't have stays (see CR 122.5). The outcome is the permanent given the counters, and
/// how many moved.
#[cold]
#[inline(never)]
pub(crate) fn all<L: Layout>(
    run: &mut Run<'_, '_, L>,
    from: Objects,
    to: Objects,
) -> Result<Outcome<L>, Full> {
    let Some((source, onto)) = ends(run, from, to) else {
        return Ok(Outcome::NOTHING);
    };
    let s = run.state();
    let moved: Vec<(CounterKind, u64)> = (CounterKind::ALL.iter())
        .map(|&kind| (kind, any::on(s, source.slot(), Some(kind))))
        .filter(|&(_, there)| there > 0)
        .collect();
    transfer(run, source, onto, &moved)
}

/// [`KeywordEffect::MoveAllCountersOfKind`](vellum_card::KeywordEffect::MoveAllCountersOfKind):
/// "Move all [kind] counters from [from] onto [to]", every counter of `kind` at once and with no
/// choice. `from` may name one permanent, or several that give theirs up together, as "from all
/// creatures" does. `to` keeps its own. If `to` has left or can't receive `kind` counters, none
/// is removed (see CR 122.5). The outcome is the permanent given the counters, and how many
/// actually moved.
#[cold]
#[inline(never)]
pub(crate) fn all_of_kind<L: Layout>(
    run: &mut Run<'_, '_, L>,
    from: Objects,
    to: Objects,
    kind: CounterKind,
) -> Result<Outcome<L>, Full> {
    let mut onto = run.permanents(to);
    let Some(mut onto) = run.state().next_permanent(&mut onto) else {
        return Ok(Outcome::NOTHING);
    };
    // Of a stack of identical tokens only one receives, and its siblings give theirs up.
    let game = run.game();
    let one = crate::zones::tokens::stack::split_one(game.state, game.sink, onto.slot())?;
    if one != onto.slot() {
        onto = game.state.permanent_at(one).expect("the token split off");
    }
    let mut sources = run.permanents(from).slots();
    sources.remove(onto.slot());
    let s = run.state();
    let taken: Vec<(L::Slot, u64)> = (s.battlefield().iter().copied())
        .filter(|&slot| sources.contains(slot))
        .map(|slot| (slot, any::on(s, slot, Some(kind))))
        .filter(|&(_, there)| there > 0)
        .collect();
    transfer_among(run, &taken, onto, kind)
}

/// [`KeywordEffect::MoveCounters`](vellum_card::KeywordEffect::MoveCounters): "Move [count]
/// [kind] counters from [from] onto [to]", with no choice. If `from` has fewer, all of them move
/// (see CR 609.3). If either permanent is gone, or `to` can't receive `kind` counters, none is
/// removed (see CR 122.5). The outcome is the permanent given the counters, and how many moved.
#[cold]
#[inline(never)]
pub(crate) fn up_to<L: Layout>(
    run: &mut Run<'_, '_, L>,
    from: Objects,
    to: Objects,
    kind: CounterKind,
    count: Amount,
) -> Result<Outcome<L>, Full> {
    let Some((source, onto)) = ends(run, from, to) else {
        return Ok(Outcome::NOTHING);
    };
    let count = run.scene().amount(count)?.to_u64();
    let moving = count.min(any::on(run.state(), source.slot(), Some(kind)));
    if moving == 0 {
        return Ok(Outcome::NOTHING);
    }
    transfer(run, source, onto, &[(kind, moving)])
}

/// The numbers of counters from none through `most` to choose between. A list too long for one
/// choice is offered as a large X is: a game in Small stalls into Large, which lists some of the
/// numbers, `most` among them.
fn numbers_to<L: Layout>(most: u64) -> Result<L::Queue<Opt<L>, OPTIONS>, Full> {
    affordable_x_options::<L>(0, |n| Ok(n <= most))
}

/// [`CounterChoice::MoveAnyNumber`](vellum_card::CounterChoice::MoveAnyNumber): "Move any number
/// of [kind] counters from [from] onto [to]". The controller chooses a quantity from zero through
/// the number of `kind` counters on `from` as this resolves (see CR 608.2d), using
/// [`Prompt::put_counters`], then moves only that kind together (see CR 122.5). If either
/// permanent has left the battlefield, both are the same object, `from` has no counters of `kind`,
/// or `to` cannot receive counters of `kind`, nothing is asked and neither half happens.
#[cold]
#[inline(never)]
pub(crate) fn any_number<L: Layout>(
    run: &mut Run<'_, '_, L>,
    from: Objects,
    to: Objects,
    kind: CounterKind,
) -> Result<Outcome<L>, Stop> {
    let Some((source, onto)) = ends(run, from, to) else {
        return Ok(Outcome::NOTHING);
    };
    let have = any::on(run.state(), source.slot(), Some(kind));
    if have == 0 {
        return Ok(Outcome::NOTHING);
    }
    let game = run.game();
    if crate::continuous::rule_change::permanent_cant_get_counters(
        game.state,
        game.table,
        onto.slot(),
        kind,
    ) {
        return Ok(Outcome::NOTHING);
    }
    let Some(player) = run.one(Players::You) else {
        return Ok(Outcome::NOTHING);
    };
    let numbers = numbers_to::<L>(have)?;
    let most = u8::try_from(have).unwrap_or(u8::MAX);
    let question = Decision::options(
        player,
        DecisionKind::Mode,
        numbers,
        Prompt::put_counters(kind, most),
    )
    .about(Bitboard::single(onto.slot()));
    let (game, resolution) = run.resolving();
    let answer = resolution.answer(game, &question)?;
    let chosen = match question.candidates.option(answer) {
        Some(Opt::Number(n)) => n.to_u64(),
        _ => 0,
    };
    if chosen == 0 {
        return Ok(Outcome::NOTHING);
    }
    Ok(transfer(run, source, onto, &[(kind, chosen)])?)
}

/// [`CounterChoice::DistributeMovedCounters`](vellum_card::CounterChoice::DistributeMovedCounters):
/// "move any number of [kind] counters from [from] onto [to]". The controller says for each
/// permanent of `to` but the source how many of the counters not yet given it gets (see CR
/// 608.2d). The counters then leave `from` at once and arrive at once. A permanent that can't
/// get them is not asked about, so none of them is removed for it (see CR 122.5).
#[cold]
#[inline(never)]
pub(crate) fn distribute<L: Layout>(
    run: &mut Run<'_, '_, L>,
    from: Objects,
    to: Objects,
    kind: CounterKind,
) -> Result<Outcome<L>, Stop> {
    let mut from = run.permanents(from);
    let Some(source) = run.state().next_permanent(&mut from) else {
        return Ok(Outcome::NOTHING);
    };
    let Some(player) = run.one(Players::You) else {
        return Ok(Outcome::NOTHING);
    };
    let mut left = any::on(run.state(), source.slot(), Some(kind));
    let mut recipients = run
        .state()
        .others(run.permanents(to).slots(), source.slot());
    let mut shares: Vec<(L::Slot, u64)> = Vec::new();
    while left > 0
        && let Some(slot) = recipients.min(|slot| slot)
    {
        let game = run.game();
        if crate::continuous::rule_change::permanent_cant_get_counters(
            game.state, game.table, slot, kind,
        ) {
            recipients.remove(slot);
            continue;
        }
        // A player may give 0 counters to a token and still have counters left to move onto its
        // twins, so split one token off at a time instead of at most `left` up front. When
        // `source` shares a stack with twins, `others` keeps `source.slot()` so its twins are
        // split off first, and the last remaining token (`source` itself) is skipped.
        let slot = if L::Multiplicity::SUPPORTED && game.state.multiplicity(slot) > 1 {
            crate::zones::tokens::stack::split_one(game.state, game.sink, slot)?
        } else {
            recipients.remove(slot);
            if slot == source.slot() {
                continue;
            }
            slot
        };
        let numbers = numbers_to::<L>(left)?;
        let most = u8::try_from(left).unwrap_or(u8::MAX);
        let question = Decision::options(
            player,
            DecisionKind::Mode,
            numbers,
            Prompt::put_counters(kind, most),
        )
        .about(Bitboard::single(slot));
        let (game, resolution) = run.resolving();
        let answer = resolution.answer(game, &question)?;
        let share = match question.candidates.option(answer) {
            Some(Opt::Number(n)) => n.to_u64().min(left),
            _ => 0,
        };
        if share > 0 {
            shares.push((slot, share));
            left -= share;
        }
    }
    Ok(arrive(run, source, &shares, kind)?)
}

/// Removes from `source` the counters of `shares` and puts each share on its permanent, all of
/// them at once.
fn arrive<L: Layout>(
    run: &mut Run<'_, '_, L>,
    source: Permanent<L>,
    shares: &[(L::Slot, u64)],
    kind: CounterKind,
) -> Result<Outcome<L>, Full> {
    let wanted: u64 = shares.iter().map(|&(_, n)| n).sum();
    if wanted == 0 {
        return Ok(Outcome::NOTHING);
    }
    let count = |n: u64| L::Count::try_from_u64(n).ok_or_else(Full::here);
    let by = Putter::effect(run.you());
    let game = run.game();
    let slot = source.slot();
    let before = any::on(game.state, slot, Some(kind));
    super::remove(game, source, kind, count(wanted)?, Some(by.player))?;
    let mut removed = before.saturating_sub(any::on(game.state, slot, Some(kind)));
    let mut affected = Bitboard::EMPTY;
    let mut total = 0;
    let mut together = listened(game.table).then(|| Together::new(by));
    for &(slot, n) in shares {
        let n = n.min(removed);
        let Some(permanent) = game.state.permanent_at(slot) else {
            continue;
        };
        if n == 0 {
            continue;
        }
        removed -= n;
        total += n;
        affected.insert(slot);
        match &mut together {
            Some(together) => {
                together.add(game, permanent, kind, count(n)?, CounterAction::Plain)?;
            }
            None => super::add(game, permanent, kind, count(n)?, by)?,
        }
    }
    if let Some(together) = together {
        together.finish(game.state, game.table)?;
    }
    Ok(Outcome::of_count(affected, count(total)?))
}

/// [`CounterChoice::MoveCountersAmong`](vellum_card::CounterChoice::MoveCountersAmong): "Move
/// any number of [kind] counters from [from] onto [to]". The controller picks one source
/// permanent at a time using [`Purpose::RemoveCountersAmong`] and may stop at zero (see CR
/// 608.2d). All chosen counters move onto `to` together so replacement effects and "one or more
/// counters" abilities see a single placement. If `to` has left the battlefield or cannot receive
/// `kind` counters, no counter is removed (see CR 122.5).
#[cold]
#[inline(never)]
pub(crate) fn move_among<L: Layout>(
    run: &mut Run<'_, '_, L>,
    from: Objects,
    to: Objects,
    kind: CounterKind,
) -> Result<Outcome<L>, Stop> {
    let mut onto_iter = run.permanents(to);
    let Some(onto) = run.state().next_permanent(&mut onto_iter) else {
        return Ok(Outcome::NOTHING);
    };
    let Some(player) = run.one(Players::You) else {
        return Ok(Outcome::NOTHING);
    };
    // See CR 122.5: if putting a counter onto `onto` isn't possible, no counter is removed.
    let cant = {
        let game = run.game();
        crate::continuous::rule_change::permanent_cant_get_counters(
            game.state,
            game.table,
            onto.slot(),
            kind,
        )
    };
    if cant {
        return Ok(Outcome::NOTHING);
    }
    let mut candidates = run.permanents(from).slots();
    candidates.remove(onto.slot());
    let mut taken: Vec<(L::Slot, u64)> = Vec::new();
    let count_taken = |taken: &[(L::Slot, u64)], slot: L::Slot| {
        taken
            .iter()
            .find(|&&(s, _)| s == slot)
            .map_or(0, |&(_, n)| n)
    };
    loop {
        let s = run.state();
        let available = candidates.filter(|slot| {
            let have = any::on(s, slot, Some(kind));
            have > count_taken(&taken, slot)
        });
        if available.is_empty() {
            break;
        }
        let (game, resolution) = run.resolving();
        let prompt = Prompt::new(Purpose::RemoveCountersAmong);
        let Some(slot) = choices::pick_or_end(game, resolution, player, available, prompt)? else {
            break;
        };
        if !candidates.contains(slot) {
            candidates.insert(slot);
        }
        if let Some((_, n)) = taken.iter_mut().find(|(s, _)| *s == slot) {
            *n += 1;
        } else {
            taken.push((slot, 1));
        }
    }
    Ok(transfer_among(run, &taken, onto, kind)?)
}

/// Removes the counters `taken` of `kind` from their respective sources and puts the total onto
/// `onto` in one call, so replacement effects and "one or more counters" abilities see a single
/// placement (see CR 122.5).
fn transfer_among<L: Layout>(
    run: &mut Run<'_, '_, L>,
    taken: &[(L::Slot, u64)],
    onto: Permanent<L>,
    kind: CounterKind,
) -> Result<Outcome<L>, Full> {
    if taken.is_empty() {
        return Ok(Outcome::NOTHING);
    }
    let count = |n: u64| L::Count::try_from_u64(n).ok_or_else(Full::here);
    let by = Putter::effect(run.you());
    let game = run.game();
    // See CR 122.5: if putting a counter onto `onto` isn't possible, no counter is removed.
    if crate::continuous::rule_change::permanent_cant_get_counters(
        game.state,
        game.table,
        onto.slot(),
        kind,
    ) {
        return Ok(Outcome::NOTHING);
    }
    let mut total: u64 = 0;
    for &(slot, n) in taken {
        if let Some(source) = game.state.permanent_at(slot) {
            let before = any::on(game.state, slot, Some(kind));
            super::remove(game, source, kind, count(n)?, Some(by.player))?;
            let after = any::on(game.state, slot, Some(kind));
            // Each token of a stack gives up its own.
            let each = before.saturating_sub(after);
            total += each.saturating_mul(game.state.multiplicity(slot));
        }
    }
    if total == 0 {
        return Ok(Outcome::NOTHING);
    }
    super::add(game, onto, kind, count(total)?, by)?;
    Ok(Outcome::of_count(
        Bitboard::single(onto.slot()),
        count(total)?,
    ))
}

/// Removes the counters `moved` from `source` and puts them on `onto` by an effect, all in one
/// instruction, so a "one or more counters" ability triggers once for them.
fn transfer<L: Layout>(
    run: &mut Run<'_, '_, L>,
    source: Permanent<L>,
    onto: Permanent<L>,
    moved: &[(CounterKind, u64)],
) -> Result<Outcome<L>, Full> {
    if moved.is_empty() {
        return Ok(Outcome::NOTHING);
    }
    let count = |n: u64| L::Count::try_from_u64(n).ok_or_else(Full::here);
    let by = Putter::effect(run.you());
    let game = run.game();
    // See CR 122.5: if putting a counter onto `onto` isn't possible, no counter of that kind is
    // removed from `source` or put onto `onto`.
    let allowed = |game: &crate::game::Game<'_, L>, kind: CounterKind| {
        !crate::continuous::rule_change::permanent_cant_get_counters(
            game.state,
            game.table,
            onto.slot(),
            kind,
        )
    };
    let mut actually_moved: Vec<(CounterKind, u64)> = Vec::new();
    let mut total: u64 = 0;
    for &(kind, n) in moved {
        if allowed(game, kind) {
            let before = any::on(game.state, source.slot(), Some(kind));
            super::remove(game, source, kind, count(n)?, Some(by.player))?;
            let after = any::on(game.state, source.slot(), Some(kind));
            let removed = before.saturating_sub(after);
            if removed > 0 {
                actually_moved.push((kind, removed));
                total += removed;
            }
        }
    }
    if total == 0 {
        return Ok(Outcome::NOTHING);
    }
    let mut together = listened(game.table).then(|| Together::new(by));
    for &(kind, n) in &actually_moved {
        match &mut together {
            Some(together) => {
                together.add(game, onto, kind, count(n)?, CounterAction::Plain)?;
            }
            None => super::add(game, onto, kind, count(n)?, by)?,
        }
    }
    if let Some(together) = together {
        together.finish(game.state, game.table)?;
    }
    Ok(Outcome::of_count(
        Bitboard::single(onto.slot()),
        count(total)?,
    ))
}
