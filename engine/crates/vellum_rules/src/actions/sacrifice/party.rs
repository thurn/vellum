//! The party a player chooses to keep.
//!
//! Implements: none. `vellum_kernel::query::party` implements CR 700.8.

use vellum_card::{Filter, Prompt, Purpose};

use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::ids::Seat;
use crate::interpret::{Run, choices};
use crate::layout::Layout;

/// Of `pool`, the creatures `player` chooses as a party (see CR 700.8): for each type of
/// [`Filter::PARTY`] in turn, one of that type that isn't in the party yet, or none. A type that
/// no creature is left for isn't asked about. The player may choose fewer than they could, unlike
/// the party a card counts, which is always the largest.
#[cold]
#[inline(never)]
pub(super) fn keep<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Seat,
    pool: Bitboard<L::Slot>,
) -> Result<Bitboard<L::Slot>, Stop> {
    let mut chosen = Bitboard::EMPTY;
    for &role in Filter::PARTY {
        let offered = run.scene().passing(pool & !chosen, role);
        if offered.is_empty() {
            continue;
        }
        let (game, resolution) = run.resolving();
        let prompt = Prompt::new(Purpose::KeepUpTo).count(1).most(1);
        let picked = resolution.described_by(role, |resolution| {
            choices::pick_or_end(game, resolution, player, offered, prompt)
        })?;
        if let Some(slot) = picked {
            chosen.insert(slot);
        }
    }
    Ok(chosen)
}
