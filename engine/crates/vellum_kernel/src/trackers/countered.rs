//! Which kinds of permanent each player put a counter on this turn: one bit for each filter a card of
//! the game asks about, set as the counter is put, so that the answer survives the permanent
//! (`vellum_card`'s `Condition::PutCounterOnThisTurn`).
//!
//! Implements: none. Notes and reads the kinds of permanent that card conditions ask about.

use vellum_card::{Filter, Players};

use super::{Count, Tallies};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::State;
use crate::table::GameTable;

impl Tallies {
    /// The filters of the permanents the cards of the game ask whether a player put a counter on
    /// this turn (`vellum_card`'s `Condition::PutCounterOnThisTurn`), each once. A filter's
    /// position is its bit in [`Count::CounteredKinds`].
    #[inline]
    pub fn countered_filters(&self) -> &[&'static Filter] {
        &self.countered_filters
    }
}

impl<L: Layout> State<L> {
    /// The kinds a card of the game asks about ([`Tallies::countered_filters`]) that the permanent
    /// in `slot`, which `putter` puts a counter on, is. It writes nothing, so that every permanent
    /// of a placement is read before any is noted ([`State::note_countered_kinds`]).
    ///
    /// # Errors
    ///
    /// [`Full`] if a kind's number is past the bits of [`Layout::Count`].
    pub fn countered_kinds_of(
        &self,
        t: &GameTable,
        putter: Seat,
        slot: L::Slot,
    ) -> Result<L::Count, Full> {
        self.kinds_accepting(t, t.tallies().countered_filters(), putter, slot)
    }

    /// Notes that `putter` put a counter on a permanent of the kinds `kinds`
    /// ([`State::countered_kinds_of`]).
    ///
    /// # Errors
    ///
    /// [`Full`] if the count has no room.
    pub fn note_countered_kinds(
        &mut self,
        t: &GameTable,
        putter: Seat,
        kinds: L::Count,
    ) -> Result<(), Full> {
        self.note_kinds(t, Count::CounteredKinds, None, putter, kinds, false)?;
        Ok(())
    }

    /// Whether `player` put a counter this turn on a permanent that `filter` accepted as it was
    /// put, for a filter some card of the game asks about ([`Tallies::countered_filters`]).
    pub fn put_counter_on_kind(&self, t: &GameTable, filter: &Filter, player: Seat) -> bool {
        let filters = t.tallies().countered_filters();
        self.noted_kind(t, Count::CounteredKinds, filters, filter, player)
    }

    /// Whether any of `players` put one ([`State::put_counter_on_kind`]), for a static ability of
    /// a permanent `you` control as its layer applies.
    pub fn put_counter_on_kind_for(
        &self,
        t: &GameTable,
        you: Seat,
        players: Players,
        filter: &Filter,
    ) -> bool {
        let named = self.tally_players(you, players);
        (self.with_departed_actors(players, named).in_seat_order())
            .any(|player| self.put_counter_on_kind(t, filter, player))
    }
}
