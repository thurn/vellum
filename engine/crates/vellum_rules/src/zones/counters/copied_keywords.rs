//! A keyword counter for each keyword that one permanent has and another lacks.
//!
//! Implements: none. The counters are the keyword counters of CR 122.1b, put as CR 122.6 says.

use vellum_card::{KeywordEffect, Keywords, Objects};
use vellum_kernel::Number as _;

use super::Putter;
use super::together::{Together, listened};
use crate::bitboard::Bitboard;
use crate::fixed::Full;
use crate::interpret::{Outcome, Run};
use crate::layout::Layout;
use crate::replacement::event::CounterAction;
use crate::state::CounterKind;

/// [`KeywordEffect::CopyKeywordCounters`]: "If [from] has haste and [to] doesn't, put a haste
/// counter on [to]. Do the same for [the other keywords]." Both are read once, as this applies,
/// and the counters are put together. A `from` or `to` that left the battlefield gives or gets
/// none. The outcome is the permanent given the counters, and how many.
#[cold]
#[inline(never)]
pub(crate) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    from: Objects,
    to: Objects,
    keywords: Keywords,
) -> Result<Outcome<L>, Full> {
    let mut sources = run.permanents(from);
    let mut onto = run.permanents(to);
    let Some(source) = run.state().next_permanent(&mut sources) else {
        return Ok(Outcome::NOTHING);
    };
    let Some(onto) = run.state().next_permanent(&mut onto) else {
        return Ok(Outcome::NOTHING);
    };
    let by = Putter::effect(run.you());
    let game = run.game();
    let has = game.state.keywords(game.table, source.slot());
    let had = game.state.keywords(game.table, onto.slot());
    let kinds: Vec<CounterKind> = KeywordEffect::copied_counters(keywords)
        .filter(|kind| has.contains(kind.keywords()) && !had.contains(kind.keywords()))
        .collect();
    if kinds.is_empty() {
        return Ok(Outcome::NOTHING);
    }
    let mut together = listened(game.table).then(|| Together::new(by));
    let one = L::Count::ONE;
    let put = u64::try_from(kinds.len()).unwrap_or(u64::MAX);
    let put = L::Count::try_from_u64(put).ok_or_else(Full::here)?;
    for kind in kinds {
        match &mut together {
            Some(together) => together.add(game, onto, kind, one, CounterAction::Plain)?,
            None => super::add(game, onto, kind, one, by)?,
        }
    }
    if let Some(together) = together {
        together.finish(game.state, game.table)?;
    }
    Ok(Outcome::of_count(Bitboard::single(onto.slot()), put))
}
