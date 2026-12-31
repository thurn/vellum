//! "For each permanent, choose a counter on it. You may put an additional counter of that kind
//! on that permanent" ([`vellum_card::ChoiceEffect::AddOneCounterEach`]).
//!
//! Implements: none. Puts counters as its parent module does (see CR 122.1).

use vellum_card::Filter;
use vellum_card::effect::build::permanents;
use vellum_kernel::Number as _;

use super::any::{answered, asking, kinds, only_kind};
use crate::bitboard::Bitboard;
use crate::card::{Prompt, Purpose, Stop};
use crate::interpret::{Outcome, Run, choices};
use crate::layout::Layout;

/// The ability's controller picks any of the permanents with counters, then which kind each of
/// those with more than one gets another of (see [CR 608.2d]): "If an effect of a spell or
/// ability offers any choices other than choices already made as part of casting the spell,
/// activating the ability, or otherwise putting the spell or ability on the stack, the player
/// announces these while applying the effect." Declining a permanent is leaving it unpicked.
/// Every choice is made before any counter is put on. The outcome is the permanents that got one.
///
/// [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
#[cold]
#[inline(never)]
pub(crate) fn add_one<L: Layout>(
    run: &mut Run<'_, '_, L>,
    among: Filter,
) -> Result<Outcome<L>, Stop> {
    let you = run.you();
    let mut named = run.permanents(permanents(among));
    let mut countered = Bitboard::EMPTY;
    while let Some(permanent) = run.state().next_permanent(&mut named) {
        let slot = permanent.slot();
        if kinds(run.state(), slot, None).next().is_some() {
            countered.insert(slot);
        }
    }
    let (game, resolution) = run.resolving();
    // Identical tokens may share a place, and each pick takes one of them.
    let most = u32::try_from(game.state.each_token(countered).count()).unwrap_or(u32::MAX);
    let prompt = Prompt::new(Purpose::Choose).most(u16::try_from(most).unwrap_or(u16::MAX));
    let mut picked = Vec::new();
    let mut left = countered;
    while !left.is_empty() && (picked.len() as u64) < u64::from(most) {
        let Some(slot) = choices::pick_or_end(game, resolution, you, left, prompt)? else {
            break;
        };
        // A pick from a stack of tokens is a token split from it, and the stack is still there.
        left.remove(slot);
        picked.push(slot);
    }
    let mut chosen = Vec::new();
    for slot in picked {
        let kind = if let Some(only) = only_kind(game.state, slot, None) {
            only
        } else {
            let prompt = Prompt::new(Purpose::AddCounterKind);
            let Some(d) = asking(you, kinds(game.state, slot, None), false, prompt)? else {
                continue;
            };
            let d = d.about(Bitboard::single(slot));
            let answer = resolution.answer(game, &d)?;
            let Some(kind) = answered(d.candidates.option(answer)) else {
                continue;
            };
            kind
        };
        chosen.push((slot, kind));
    }
    let mut got = Bitboard::EMPTY;
    for (slot, kind) in chosen {
        let Some(permanent) = game.state.permanent_at(slot) else {
            continue;
        };
        super::add(
            game,
            permanent,
            kind,
            L::Count::ONE,
            super::Putter::effect(you),
        )?;
        got.insert(slot);
    }
    if got.is_empty() {
        Ok(Outcome::NOTHING)
    } else {
        Ok(Outcome::acted_on(run.state(), got))
    }
}
