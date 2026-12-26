//! How often each player cycled a card with the name of one that asks, over the entire game: "if
//! you've cycled a card named Yidaro, Wandering Monster four or more times this game".
//!
//! Each player has one [`Layout::Count`], with [`BITS`] bits for each card that asks
//! ([`super::Tallies::cycled`]), so [`crate::Small`] has room for two such cards. A game with more
//! goes on in [`crate::Large`] once one of the others is cycled. A game with none keeps nothing.
//!
//! Implements: none. Stores what the rules of cycling note.

use crate::fixed::Full;
use crate::ids::{CardId, Seat};
use crate::layout::{Layout, Number as _, Table as _, UnsignedNumber as _};
use crate::state::State;
use crate::table::GameTable;

/// The bits of one card's count.
const BITS: usize = 4;

/// The most times counted: [`vellum_card::Condition::CYCLES_COUNTED`]. Cycling past it changes no
/// answer a card can ask for.
const MOST: u64 = vellum_card::Condition::CYCLES_COUNTED as u64;

const _: () = assert!(MOST == (1 << BITS) - 1);

/// The lowest bit of the count of `card`, if a card of the game with its name asks.
fn shift<C: CardId>(t: &GameTable, card: C) -> Option<usize> {
    let asked = t.tallies().cycled();
    let place = asked.iter().position(|&at| at == card.index())?;
    Some(place * BITS)
}

impl<L: Layout> State<L> {
    /// Notes that `player` cycled `card` (see CR 702.29c), if a card with its name asks. In any
    /// other game it writes nothing.
    ///
    /// # Errors
    ///
    /// [`Full`] if [`Layout::Count`] has no room for the count of that card.
    #[cold]
    #[inline(never)]
    pub fn note_cycled(&mut self, t: &GameTable, player: Seat, card: L::Card) -> Result<(), Full> {
        let Some(shift) = shift(t, card) else {
            return Ok(());
        };
        let counts = &mut self.trackers.game_cycles.as_mut_slice()[player.index()];
        let now = counts.to_u64();
        if shift + BITS > u64::BITS as usize {
            return Err(Full::here());
        }
        if (now >> shift) & MOST < MOST {
            *counts = L::Count::try_from_u64(now + (1 << shift)).ok_or_else(Full::here)?;
        }
        Ok(())
    }

    /// How many times `player` has cycled a card named as `card` is this game, up to
    /// [`vellum_card::Condition::CYCLES_COUNTED`]. Zero for a card that does not ask.
    pub fn times_cycled(&self, t: &GameTable, player: Seat, card: L::Card) -> u8 {
        let counts = self.trackers.game_cycles[player.index()].to_u64();
        shift(t, card)
            .and_then(|shift| counts.checked_shr(u32::try_from(shift).ok()?))
            .map_or(0, |counts| u8::try_from(counts & MOST).unwrap_or(u8::MAX))
    }
}
