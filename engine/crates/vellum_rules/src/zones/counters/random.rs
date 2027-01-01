//! Choosing a counter a permanent lacks, then putting one of that kind on it.
//!
//! Implements: none. Puts counters as its parent module does (see CR 122.6).

use vellum_card::{CounterKind, Objects};
use vellum_kernel::Number as _;

use super::together::{Together, listened};
use super::{Putter, add};
use crate::bitboard::Bitboard;
use crate::fixed::Full;
use crate::interpret::{Outcome, Run};
use crate::layout::Layout;
use crate::replacement::event::CounterAction;
use crate::zones::tokens::stack::apart;

/// Chooses among kinds missing from each permanent, even if it has the ability a counter would
/// give it by another means. See CR 122.1b: "A keyword counter on a permanent or on a card in a
/// zone other than the battlefield causes that object to gain that keyword."
#[cold]
#[inline(never)]
pub(crate) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    objects: Objects,
    kinds: &[CounterKind],
) -> Result<Outcome<L>, Full> {
    let mut permanents = run.permanents(objects);
    let by = Putter::resolving(run);
    let player = run.you();
    let game = run.game();
    let mut together = listened(game.table).then(|| Together::new(by));
    let mut outcome = Outcome::NOTHING;
    while let Some(permanent) = game.state.next_permanent(&mut permanents) {
        let slot = permanent.slot();
        let missing: Vec<_> = kinds
            .iter()
            .copied()
            .filter(|&kind| game.state.counters_of(slot, kind).is_zero())
            .collect();
        let Some(last) = missing.len().checked_sub(1) else {
            continue;
        };
        let last = u32::try_from(last).expect("the counter catalog fits in u32");
        // One draw for each token. Equal tokens can get different counters.
        let tokens = apart(game.state, game.sink, Bitboard::single(slot), u64::MAX)?;
        let mut tokens = game.state.permanents_in(tokens);
        while let Some(permanent) = game.state.next_permanent(&mut tokens) {
            let choice = if last == 0 {
                0
            } else {
                crate::chance::random_number(game.state, game.sink, player, 0, last)?
            };
            let kind = missing[choice as usize];
            match &mut together {
                Some(together) => {
                    together.add(game, permanent, kind, L::Count::ONE, CounterAction::Plain)?;
                }
                None => add(game, permanent, kind, L::Count::ONE, by)?,
            }
            let amount = game.state.counters_of(permanent.slot(), kind);
            if !amount.is_zero() {
                outcome = outcome.with(Outcome::of_count(
                    Bitboard::single(permanent.slot()),
                    amount,
                ))?;
            }
        }
    }
    if let Some(together) = together {
        together.finish(game.state, game.table)?;
    }
    Ok(outcome)
}
