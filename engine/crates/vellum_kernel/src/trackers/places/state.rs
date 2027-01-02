//! The counts a game keeps at the places its table assigns, as the table finds them and the state
//! writes and reads them.
//!
//! Implements: none. Writes and reads the per-turn counts that card abilities query.

use vellum_card::{CardDef, CounterKind, Filter, Span, Words, ZoneMoves};
#[cfg(doc)]
use vellum_card::{Tally, trigger::CastNumber};

use super::Tallies;
use crate::bitboard::Bitboard;
use crate::filter::{Evaluate as _, matches_outside};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Number as _};
use crate::memos::Memo;
use crate::state::State;
use crate::table::GameTable;
use crate::trackers::Count;

impl GameTable {
    /// Where the game keeps `player`'s `count` of `span` for each player
    /// ([`crate::State::counted`]): `None` when no card of the game reads it, and so nothing
    /// writes it. One load of the table.
    #[inline]
    pub fn tally_place(&self, count: Count, span: Span) -> Option<u8> {
        self.tallies.place(count, span)
    }

    /// Each count the game keeps of last turn: its place of this turn, which the turn's end
    /// copies to its place of last turn ([`crate::State::begin_turn`]).
    #[inline]
    pub fn last_turn_pairs(&self) -> &[(u8, u8)] {
        self.tallies.last_turn_pairs()
    }

    /// Every place the game keeps.
    #[inline]
    pub fn tallies(&self) -> &Tallies {
        &self.tallies
    }

    /// Keeps the counts of `reads` too, as a game whose cards read them would: for tests of
    /// the rules that write a count before any card reads it. Call it before the game begins.
    pub fn read_tallies(&mut self, reads: &[(Count, Span)]) {
        self.tallies.read(reads);
    }

    /// Counts the cycles of these cards, as a game whose cards ask would, for tests.
    #[cfg(test)]
    pub(crate) fn ask_cycles(&mut self, cards: &[usize]) {
        self.tallies.cycled = cards.to_vec();
    }

    /// Has a card ask about combat damage by creatures of these names, for tests.
    #[cfg(test)]
    pub(crate) fn ask_combat_victims(&mut self, names: &[&'static str]) {
        self.tallies.combat_victims = names.to_vec();
    }

    /// Has the cards at these places ask whether a player cast another spell with their name.
    #[cfg(test)]
    pub(crate) fn ask_named_casts(&mut self, cards: &[usize]) {
        self.tallies.named_casts = cards.to_vec();
    }
}

impl<L: Layout> State<L> {
    /// Counts the spell in `slot`, which `player` just cast, for each trigger's filter that
    /// accepts it ([`CastNumber::counts_matching`]) and each tally's
    /// ([`Tally::SpellsCastMatching`]), read for `player`. In a game whose cards have none it writes nothing, at the cost of one load of the table. [`Full`] as
    /// [`State::count_by`] is.
    #[inline]
    pub fn count_cast_filters(
        &mut self,
        t: &GameTable,
        player: Seat,
        slot: L::Slot,
    ) -> Result<(), Full> {
        if t.tallies().counted_casts.is_empty() {
            return Ok(());
        }
        self.count_counted_casts(t, player, slot)
    }

    #[cold]
    #[inline(never)]
    fn count_counted_casts(
        &mut self,
        t: &GameTable,
        player: Seat,
        slot: L::Slot,
    ) -> Result<(), Full> {
        let mut matched: u8 = 0;
        for (bit, &(filter, place)) in t.tallies().counted_casts.iter().enumerate() {
            if filter.matches(self, t, slot, player, &Words::NONE) {
                let row = self.trackers.counts[player.index()].as_mut();
                let n = row.get_mut(usize::from(place)).ok_or(Full::here())?;
                *n = n.checked_add(L::Count::ONE).ok_or(Full::here())?;
                matched |= 1 << bit;
            }
        }
        if t.tallies().asks_cast_another() && matched != 0 {
            self.remember(slot, Memo::Cast(matched))?;
        }
        self.tally_changed(t);
        Ok(())
    }

    /// Whether the spell in `slot`, or the spell that became the permanent in `slot`, was
    /// accepted by `filter` as it became cast ([`State::count_cast_filters`]).
    pub fn cast_matched(&self, t: &GameTable, slot: L::Slot, filter: &Filter) -> bool {
        let bit = t.tallies().cast_filter_bit(filter);
        bit != 0 && self.cast_filters(slot).unwrap_or(0) & bit != 0
    }

    /// How many spells `filter` accepts `player` cast this turn, each judged as it became
    /// cast, for the filter of a trigger or a tally that counts them
    /// ([`State::count_cast_filters`]).
    pub fn casts_matching(&self, t: &GameTable, filter: &Filter, player: Seat) -> L::Count {
        (t.tallies().counted_casts.iter())
            .find(|(counted, _)| counted == filter)
            .and_then(|&(_, place)| {
                let row = self.trackers.counts[player.index()].as_ref();
                row.get(usize::from(place)).copied()
            })
            .unwrap_or(L::Count::ZERO)
    }

    /// Adds `by` to `player`'s count at `place`, that of the permanents a filter accepts which
    /// entered the battlefield this turn ([`Tallies::entered_matching`]) or of the moves
    /// between zones of one kind ([`Tallies::moves`]) or of the counters removed
    /// from permanents ([`Tallies::removed`]) or of the permanents a filter accepts that they
    /// sacrificed ([`Tallies::sacrificed_matching`]) or of the permanents counted once each
    /// ([`Tallies::met_counts`]). [`Full`] as [`State::count_by`] is.
    pub fn count_at(
        &mut self,
        t: &GameTable,
        place: u8,
        player: Seat,
        by: L::Count,
    ) -> Result<(), Full> {
        let row = self.trackers.counts[player.index()].as_mut();
        let n = row.get_mut(usize::from(place)).ok_or(Full::here())?;
        *n = n.checked_add(by).ok_or(Full::here())?;
        self.tally_changed(t);
        Ok(())
    }

    /// How many permanents `filter` accepts entered the battlefield under `player`'s control this
    /// turn, each judged as it entered ([`State::count_at`]).
    pub fn entered_matching(&self, t: &GameTable, filter: &Filter, player: Seat) -> L::Count {
        (t.tallies().entered_matching.iter())
            .find(|(counted, _)| *counted == filter)
            .and_then(|&(_, place)| {
                let row = self.trackers.counts[player.index()].as_ref();
                row.get(usize::from(place)).copied()
            })
            .unwrap_or(L::Count::ZERO)
    }

    /// How many of the moves between zones that `moves` names count for `player` this turn, each
    /// object judged as it moved ([`State::count_at`]).
    pub fn moves_matching(&self, t: &GameTable, moves: &ZoneMoves, player: Seat) -> L::Count {
        (t.tallies().moves.iter())
            .find(|(counted, _)| counted == moves)
            .and_then(|&(_, place)| {
                let row = self.trackers.counts[player.index()].as_ref();
                row.get(usize::from(place)).copied()
            })
            .unwrap_or(L::Count::ZERO)
    }

    /// How many counters of `kind` were removed this turn from permanents `player` controlled as
    /// they were ([`State::count_at`]).
    pub fn counters_removed(&self, t: &GameTable, kind: CounterKind, player: Seat) -> L::Count {
        (t.tallies().removed.iter())
            .find(|(counted, _)| *counted == kind)
            .and_then(|&(_, place)| {
                let row = self.trackers.counts[player.index()].as_ref();
                row.get(usize::from(place)).copied()
            })
            .unwrap_or(L::Count::ZERO)
    }

    /// Counts one die that `player` rolled and kept, with its final `result`, among the dice of the
    /// turn ([`Count::DiceRolled`]) and for a card that asks about that result
    /// (`vellum_card`'s `Tally::RolledValue`). [`Full`] as [`State::count_at`] is.
    #[cold]
    #[inline(never)]
    pub fn count_die(&mut self, t: &GameTable, player: Seat, result: i64) -> Result<(), Full> {
        let tallies = t.tallies();
        let asked = tallies.rolled.iter().find(|&&(value, _)| value == result);
        for place in (tallies.place(Count::DiceRolled, Span::ThisTurn).into_iter())
            .chain(asked.map(|&(_, place)| place))
        {
            self.count_at(t, place, player, L::Count::ONE)?;
        }
        Ok(())
    }

    /// How many dice `player` rolled this turn whose final result was `value`
    /// ([`State::count_die`]).
    pub fn rolled_value(&self, t: &GameTable, value: i64, player: Seat) -> L::Count {
        (t.tallies().rolled.iter())
            .find(|&&(counted, _)| counted == value)
            .and_then(|&(_, place)| {
                let row = self.trackers.counts[player.index()].as_ref();
                row.get(usize::from(place)).copied()
            })
            .unwrap_or(L::Count::ZERO)
    }

    /// How many permanents `filter` accepts `player` sacrificed this turn, each judged just before
    /// it left the battlefield ([`State::count_at`]).
    pub fn sacrificed_matching(&self, t: &GameTable, filter: &Filter, player: Seat) -> L::Count {
        (t.tallies().sacrificed.iter())
            .find(|(counted, _)| *counted == filter)
            .and_then(|&(_, place)| {
                let row = self.trackers.counts[player.index()].as_ref();
                row.get(usize::from(place)).copied()
            })
            .unwrap_or(L::Count::ZERO)
    }

    /// Counts the card in `slot`, which `player` is discarding, for each filter whose matching
    /// discards a card of the game counts ([`Tallies::discarded_matching`]). It is judged by the
    /// characteristics it has outside the battlefield and the stack. [`Full`] as
    /// [`State::count_at`] is.
    #[cold]
    #[inline(never)]
    pub fn count_discarded(
        &mut self,
        t: &GameTable,
        player: Seat,
        slot: L::Slot,
    ) -> Result<(), Full> {
        let card = t.def(self.card_really_is(slot));
        for &(filter, place) in t.tallies().discarded_matching() {
            if discards_match(&filter, card, player) {
                self.count_at(t, place, player, L::Count::ONE)?;
            }
        }
        Ok(())
    }

    /// Whether the cards of `batch` that `filter` accepts, which `player` just discarded
    /// together, are all the cards it accepts that `player` has discarded this turn
    /// ([`State::count_discarded`]), so that they were discarded "for the first time each turn".
    /// Cards discarded before the asking ability's object was on the battlefield count too.
    pub fn first_discards_of(
        &self,
        t: &GameTable,
        filter: &Filter,
        player: Seat,
        batch: Bitboard<L::Slot>,
    ) -> bool {
        let matched = batch
            .iter()
            .filter(|&slot| discards_match(filter, t.def(self.card_really_is(slot)), player))
            .count();
        let counted = (t.tallies().discarded_matching().iter())
            .find(|(counted, _)| counted == filter)
            .and_then(|&(_, place)| {
                let row = self.trackers.counts[player.index()].as_ref();
                row.get(usize::from(place)).copied()
            });
        counted.is_some_and(|counted| usize::try_from(counted.to_i64()) == Ok(matched))
    }
}

/// Whether `filter` accepts `card`, discarded by `player`: the same answer as the card is counted
/// and as its batch is matched.
fn discards_match(filter: &Filter, card: &CardDef, player: Seat) -> bool {
    matches_outside(filter, card, player, &Words::NONE, 0)
}
