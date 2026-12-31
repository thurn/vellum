//! Which permanents one player sacrifices where they choose a number of them.
//!
//! Implements: none. The parent module sacrifices what is chosen here.

use vellum_card::Filter;

use crate::bitboard::Bitboard;
use crate::card::{Prompt, Purpose, Stop};
use crate::ids::Seat;
use crate::interpret::{Run, choices};
use crate::layout::Layout;

/// `count` of the `candidates` that `player` chooses, or all of them when there are no more,
/// which asks nothing. `filter` is what the question says is sacrificed.
#[cold]
#[inline(never)]
pub(crate) fn pick_to_sacrifice<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Seat,
    mut candidates: Bitboard<L::Slot>,
    filter: Filter,
    count: u32,
) -> Result<Bitboard<L::Slot>, Stop> {
    if run.state().each_token(candidates).count() <= u64::from(count) {
        return Ok(candidates);
    }
    let (game, resolution) = run.resolving();
    let mut theirs = Bitboard::EMPTY;
    while game.state.each_token(theirs).count() < u64::from(count) {
        let left = u16::try_from(u64::from(count) - game.state.each_token(theirs).count())
            .unwrap_or(u16::MAX);
        let prompt = Prompt::new(Purpose::Sacrifice).most(left);
        // The question names what is sacrificed: "Sacrifice an artifact or creature."
        let slot = resolution.described_by(filter, |resolution| {
            choices::pick(game, resolution, player, candidates, prompt)
        })?;
        // See CR 701.21a: "To sacrifice a permanent, its controller moves it from
        // the battlefield directly to its owner's graveyard." Each pick names one
        // permanent. The other tokens in its stack remain eligible.
        let picked = crate::zones::tokens::stack::split_one(game.state, game.sink, slot)?;
        if picked == slot {
            candidates.remove(slot);
        }
        theirs.insert(picked);
    }
    Ok(theirs)
}
