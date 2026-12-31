//! One counter of each kind that some permanents have, each put on one permanent that a player
//! chooses among others.
//!
//! Implements: none. The question is one of CR 608.2d and the counters are those of CR 122.6.

use vellum_card::{Objects, Prompt};

use super::together::{Together, listened};
use super::{Putter, any};
use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::interpret::{Outcome, Run, choices};
use crate::layout::Layout;
use crate::replacement::event::CounterAction;
use crate::state::CounterKind;
use crate::zones::tokens::stack::split_one;
use vellum_kernel::Number as _;

/// [`CounterChoice::PutEachKindAmong`](vellum_card::CounterChoice::PutEachKindAmong): "For each kind
/// of counter among [permanents], put a counter of that kind on either of [permanents]." The kinds
/// are read once, as this applies, each once however many permanents have it (see [CR 122.1]):
/// "Counters with the same name or description are interchangeable." The controller chooses a
/// permanent of `onto` for each kind (see [CR 608.2d]): "the player announces these while applying
/// the effect." Then all the counters are put together. The outcome is the counters put.
///
/// The counters go on after the last choice, so two like tokens look alike until then. One already
/// picked for a kind is offered apart from one that is not, since a second counter on it makes
/// another game than one on each.
///
/// [CR 122.1]: https://yawgatog.com/resources/magic-rules/#R1221
/// [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
#[cold]
#[inline(never)]
pub(crate) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    among: Objects,
    onto: Objects,
) -> Result<Outcome<L>, Stop> {
    let having = run.permanents(among).slots();
    let s = run.state();
    let kinds: Vec<CounterKind> = (CounterKind::ALL.iter().copied())
        .filter(|&kind| {
            having
                .one_per_stack()
                .sum(|slot| any::on(s, slot, Some(kind)))
                > 0
        })
        .collect();
    let named = run.permanents(onto).slots();
    let (game, resolution) = run.resolving();
    let player = resolution.controller();
    // Tokens of one stack are apart, and no more of them than there are kinds can get one.
    let mut fresh = Bitboard::EMPTY;
    let most = u64::try_from(kinds.len()).unwrap_or(u64::MAX);
    for slot in named.one_per_stack().sorted(|slot| slot) {
        for _ in 0..game.state.multiplicity(slot).min(most) {
            fresh.insert(split_one(game.state, game.sink, slot)?);
        }
    }
    if fresh.is_empty() {
        return Ok(Outcome::NOTHING);
    }
    let mut picked = Bitboard::EMPTY;
    let mut placed = Vec::new();
    for kind in kinds {
        let options = crate::engine::collapse(game.state, fresh) | picked;
        let prompt = Prompt::put_counter_on(kind);
        let slot = choices::pick_prepared(game, resolution, player, options, prompt, picked)?;
        fresh.remove(slot);
        picked.insert(slot);
        placed.push((slot, kind));
    }
    let by = Putter::effect(player);
    let mut together = listened(game.table).then(|| Together::new(by));
    let one = L::Count::ONE;
    let mut put = 0;
    for (slot, kind) in placed {
        let Some(permanent) = game.state.permanent_at(slot) else {
            continue;
        };
        match &mut together {
            Some(together) => together.add(game, permanent, kind, one, CounterAction::Plain)?,
            None => super::add(game, permanent, kind, one, by)?,
        }
        put += 1;
    }
    if let Some(together) = together {
        together.finish(game.state, game.table)?;
    }
    Ok(Outcome::of(picked, put)?)
}
