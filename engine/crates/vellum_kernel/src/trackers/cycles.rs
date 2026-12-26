//! How often each player cycled a card, and cast a spell, with the name of one that asks, over the
//! entire game: "if you've cycled a card named Yidaro, Wandering Monster four or more times this
//! game", "if you've cast another spell named [this spell's name] this game".
//!
//! Each player has one [`Layout::Count`], with [`CYCLE_BITS`] bits for each card that asks about
//! cycling ([`super::Tallies::cycled`]) and above them [`CAST_BITS`] for each that asks about casts
//! ([`super::Tallies::named_casts`]), so [`crate::Small`] has room for two of the first or four of
//! the second. A game with more goes on in [`crate::Large`] once one of the others is cycled or
//! cast. A game with none keeps nothing.
//!
//! Implements: none. Stores what the rules of cycling and casting note.

use crate::filter::same_name;
use crate::fixed::Full;
use crate::ids::{CardId, Seat};
use crate::layout::{Layout, Number as _, Table as _, UnsignedNumber as _};
use crate::state::State;
use crate::table::GameTable;

/// The bits of one card's count of cycles.
const CYCLE_BITS: usize = 4;

/// The bits of one card's count of casts: none, one, two, or three and more. A card asks only for
/// one cast other than its own.
const CAST_BITS: usize = 2;

const _: () = assert!(vellum_card::Condition::CYCLES_COUNTED as u64 == most(CYCLE_BITS));

/// The most that `bits` bits count. Counting past it changes no answer a card can ask for.
const fn most(bits: usize) -> u64 {
    (1 << bits) - 1
}

/// The lowest bit of the count of cycles of `card`, if a card of the game with its name asks.
fn cycles_shift(t: &GameTable, card: impl CardId) -> Option<usize> {
    let asked = t.tallies().cycled();
    let place = asked.iter().position(|&at| at == card.index())?;
    Some(place * CYCLE_BITS)
}

/// The lowest bit of the count of casts of the card at `place` of those that ask about them.
fn casts_shift(t: &GameTable, place: usize) -> usize {
    t.tallies().cycled().len() * CYCLE_BITS + place * CAST_BITS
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
        cycles_shift(t, card).map_or(Ok(()), |shift| self.add_to_name(player, shift, CYCLE_BITS))
    }

    /// How many times `player` has cycled a card named as `card` is this game, up to
    /// [`vellum_card::Condition::CYCLES_COUNTED`]. Zero for a card that does not ask.
    pub fn times_cycled(&self, t: &GameTable, player: Seat, card: L::Card) -> u8 {
        cycles_shift(t, card).map_or(0, |shift| self.named_count(player, shift, CYCLE_BITS))
    }

    /// Notes that `player` cast the spell in `slot` (see CR 601.2i), for each card that asks about
    /// casts of a name the spell has. A spell cast face down has none.
    ///
    /// # Errors
    ///
    /// [`Full`] if [`Layout::Count`] has no room for the count of that card.
    #[cold]
    #[inline(never)]
    #[allow(
        clippy::disallowed_methods,
        reason = "a card's text names the card by its printed name"
    )]
    pub fn note_named_cast(
        &mut self,
        t: &GameTable,
        player: Seat,
        slot: L::Slot,
    ) -> Result<(), Full> {
        let names = self.names_of(t, slot);
        for (place, &card) in t.tallies().named_casts().iter().enumerate() {
            let asked = t.def(L::Card::from_index(card)).front().name;
            if same_name(names, [Some(asked), None]) {
                self.add_named_cast(t, player, place)?;
            }
        }
        Ok(())
    }

    /// Counts one more cast by `player` for the card at `place` of those that ask.
    pub(super) fn add_named_cast(
        &mut self,
        t: &GameTable,
        player: Seat,
        place: usize,
    ) -> Result<(), Full> {
        self.add_to_name(player, casts_shift(t, place), CAST_BITS)
    }

    /// How many spells named as `card` is `player` has cast this game, up to three. Zero for a card
    /// that does not ask.
    pub fn named_casts(&self, t: &GameTable, player: Seat, card: L::Card) -> u8 {
        let mut asked = t.tallies().named_casts().iter();
        asked.position(|&at| at == card.index()).map_or(0, |place| {
            self.named_count(player, casts_shift(t, place), CAST_BITS)
        })
    }

    /// Adds one to the count of `player` that has `bits` bits from `shift` up, unless it is full.
    fn add_to_name(&mut self, player: Seat, shift: usize, bits: usize) -> Result<(), Full> {
        let counts = &mut self.trackers.game_names.as_mut_slice()[player.index()];
        let now = counts.to_u64();
        if shift + bits > u64::BITS as usize {
            return Err(Full::here());
        }
        if (now >> shift) & most(bits) < most(bits) {
            *counts = L::Count::try_from_u64(now + (1 << shift)).ok_or_else(Full::here)?;
        }
        Ok(())
    }

    /// The count of `player` that has `bits` bits from `shift` up.
    fn named_count(&self, player: Seat, shift: usize, bits: usize) -> u8 {
        let counts = self.trackers.game_names[player.index()].to_u64();
        u32::try_from(shift)
            .ok()
            .and_then(|shift| counts.checked_shr(shift))
            .map_or(0, |counts| {
                u8::try_from(counts & most(bits)).unwrap_or(u8::MAX)
            })
    }
}
