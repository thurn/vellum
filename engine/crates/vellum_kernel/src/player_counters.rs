//! Counters that belong to a player and persist across turns.
//!
//! In [CR 122.1], "A counter is a marker placed on an object or player". The player's
//! counters share one row per kind because "Counters with the same name or description
//! are interchangeable."
//!
//! [CR 122.1]: https://yawgatog.com/resources/magic-rules/#R1221
//!
//! Implements: CR 122.1 only, CR 810.10 only

use vellum_card::CounterKind;

use crate::fit::{Misfit, fits_number, room};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::invariants::{Violation, check};
use crate::layout::{Layout, Number, Queue, Small};
use crate::player_set::PlayerSet;
use crate::relayout::{Relayout, number, queue};
use crate::state::State;
use crate::static_ability::Inputs;
use crate::table::{Capability, GameTable};

const ROWS: usize = 8;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct Row<L: Layout> {
    player: Seat,
    kind: CounterKind,
    count: L::Count,
}

impl<L: Layout> Default for Row<L> {
    fn default() -> Self {
        Self {
            player: Seat::P0,
            kind: CounterKind::ALL[0],
            count: L::Count::ZERO,
        }
    }
}

/// Rows ordered by seat and kind, with no row for a zero count.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub(crate) struct PlayerCounters<L: Layout> {
    rows: L::Queue<Row<L>, ROWS>,
}

impl Copy for PlayerCounters<Small> {}

impl<L: Layout> PlayerCounters<L> {
    pub(crate) fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }

    fn search(&self, player: Seat, kind: CounterKind) -> Result<usize, usize> {
        self.rows
            .as_slice()
            .binary_search_by_key(&(player.get(), kind as u16), |row| {
                (row.player.get(), row.kind as u16)
            })
    }

    pub(crate) fn fits<M: Layout>(&self) -> Result<(), Misfit> {
        room(
            "player counter rows",
            self.rows.len(),
            <M::Queue<Row<M>, ROWS> as Queue<_>>::CAPACITY,
        )?;
        for row in self.rows.iter() {
            fits_number::<M::Count>("player counters", row.count.to_i64())?;
        }
        Ok(())
    }

    pub(crate) fn check(&self, t: &GameTable) -> Result<(), Violation> {
        check(
            self.is_empty() || t.can(Capability::PlayerCounters),
            "player counters in a game with no card that uses them",
            None,
        )?;
        for (i, row) in self.rows.iter().enumerate() {
            check(
                row.count > L::Count::ZERO && self.search(row.player, row.kind) == Ok(i),
                "player counter rows must have a positive count and a unique, ordered key",
                None,
            )?;
        }
        Ok(())
    }
}

impl<L: Layout> Relayout for PlayerCounters<L> {
    type In<M: Layout> = PlayerCounters<M>;

    fn relayout<M: Layout>(&self) -> PlayerCounters<M> {
        PlayerCounters {
            rows: queue(self.rows.as_slice(), |row| Row {
                player: row.player,
                kind: row.kind,
                count: number(row.count),
            }),
        }
    }
}

impl<L: Layout> State<L> {
    /// How many counters of this kind the player has (CR 122.1).
    #[inline(never)]
    pub fn player_counters_of(&self, player: Seat, kind: CounterKind) -> L::Count {
        let rows = &self.player_counters;
        rows.search(player, kind)
            .map_or(L::Count::ZERO, |at| rows.rows.as_slice()[at].count)
    }

    /// How many counters of this kind `you`, or all of the opponents of `you` together, have
    /// (CR 122.1), as a characteristic-defining ability reads it off the battlefield
    /// ([`Amount::PlayerCounters`](vellum_card::Amount::PlayerCounters)).
    #[cold]
    #[inline(never)]
    pub(crate) fn counters_defined(
        &self,
        you: Seat,
        players: vellum_card::Players,
        kind: CounterKind,
    ) -> usize {
        let count = |player| {
            usize::try_from(self.player_counters_of(player, kind).to_i64()).unwrap_or(usize::MAX)
        };
        if players == vellum_card::Players::EachOpponent {
            (self.opponents_of(you).in_seat_order())
                .map(count)
                .fold(0, usize::saturating_add)
        } else {
            count(you)
        }
    }

    /// Whether any player has a counter (CR 122.1): one length test, so a reader can skip
    /// its search in a game where nobody has one.
    #[inline]
    pub fn has_player_counters(&self) -> bool {
        !self.player_counters.is_empty()
    }

    /// The player's positive counter counts in kind order (CR 122.1).
    pub fn player_counters(
        &self,
        player: Seat,
    ) -> impl Iterator<Item = (CounterKind, L::Count)> + '_ {
        self.player_counters
            .rows
            .iter()
            .filter(move |row| row.player == player)
            .map(|row| (row.kind, row.count))
    }

    /// Gives the player counters of one kind (CR 122.1). If the layout has no room
    /// for the count or a new row, leaves the store unchanged. Poison counters go to every player
    /// whose they are ([`State::holders_of_counters`]).
    #[cold]
    #[inline(never)]
    pub fn add_player_counters(
        &mut self,
        player: Seat,
        kind: CounterKind,
        amount: L::Count,
    ) -> Result<(), Full> {
        if amount == L::Count::ZERO {
            return Ok(());
        }
        // Only `Large` has teammates. It has room for any row, and their counts are equal, so if
        // one is too great the first is, before anything is written.
        for holder in self.holders_of_counters(player, kind).in_seat_order() {
            let store = &mut self.player_counters;
            match store.search(holder, kind) {
                Ok(at) => {
                    let row = &mut store.rows.as_mut_slice()[at];
                    row.count = row.count.checked_add(amount).ok_or(Full::here())?;
                }
                Err(at) => store.rows.insert(
                    at,
                    Row {
                        player: holder,
                        kind,
                        count: amount,
                    },
                )?,
            }
        }
        self.player_counters_changed();
        Ok(())
    }

    /// The players whose record of counters of `kind` changes with that of `player`: for poison,
    /// everyone who shares it ([CR 810.10]: "The poison counters are shared by the team."), and
    /// for every other kind `player` alone.
    ///
    /// [CR 810.10]: https://yawgatog.com/resources/magic-rules/#R81010
    fn holders_of_counters(&self, player: Seat, kind: CounterKind) -> PlayerSet {
        if kind == CounterKind::Poison {
            self.sharing_totals(player)
        } else {
            PlayerSet::only(player)
        }
    }

    /// Marks the layer results stale while a static ability on the battlefield compares or
    /// counts the counters a player has ([`Inputs::PLAYER_COUNTERS`]).
    fn player_counters_changed(&mut self) {
        if self.layer_inputs.contains(Inputs::PLAYER_COUNTERS) {
            self.flags.derived_dirty = true;
        }
    }

    /// Removes counters from a player who has at least this many (CR 122.1), and poison counters
    /// from every player who shares them ([`State::holders_of_counters`]).
    #[cold]
    #[inline(never)]
    pub fn remove_player_counters(&mut self, player: Seat, kind: CounterKind, amount: L::Count) {
        if amount == L::Count::ZERO {
            return;
        }
        for holder in self.holders_of_counters(player, kind).in_seat_order() {
            let store = &mut self.player_counters;
            let at = store
                .search(holder, kind)
                .expect("the player has counters of this kind");
            let row = &mut store.rows.as_mut_slice()[at];
            row.count -= amount;
            if row.count == L::Count::ZERO {
                store.rows.remove(at);
            }
        }
        self.player_counters_changed();
    }
}
