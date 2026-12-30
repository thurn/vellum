//! Seating: who was dealt into a game and who has left it, which [`crate::State::players`] and
//! [`crate::State::seated`] read.
//!
//! Implements: none. Records the seats of a game for the rules of leaving it.

use std::hash::{Hash, Hasher};

use crate::fixed::Full;
use crate::ids::{Seat, SlotId};
use crate::layout::{Item, Layout};
use crate::player_set::PlayerSet;

mod starting_decks;

/// A layout's record of the seats of a game ([`crate::Layout::Seating`]): who was dealt in,
/// and who of them has left the game since.
pub trait Seating: Item + Copy + Default {
    /// The record of a game dealt to the first `seats` seats, none of whom has left.
    fn dealt(seats: u8) -> Self;

    /// Everyone dealt into the game, those who have left included.
    fn seated(self) -> PlayerSet;

    /// The players who have left the game.
    fn left(self) -> PlayerSet;

    /// The players who have lost the current game, excluding any other departure.
    fn lost(self) -> PlayerSet;

    /// Records that `player` lost the current game.
    fn record_loss(&mut self, player: Seat);

    /// How many players began the current game (main game, subgame, or restarted game; see
    /// [CR 100.1a](https://yawgatog.com/resources/magic-rules/#R1001a): "A two-player game is
    /// a game that begins with only two players.").
    fn began_with(self) -> u8;

    /// Records the number of players who began the current game, used when copying seating
    /// across layouts.
    fn set_began_with(&mut self, players: u8);

    /// Seating for a new game (a subgame or restarted game) begun by the players still in
    /// this game, keeping the table's seats and departed players so slot tables stay aligned
    /// while recording the remaining player count as who began the new game.
    #[must_use]
    fn for_new_game(self) -> Self;

    /// How many cards each seat's starting deck had, in a game that did not begin with the
    /// table's decks: a restarted game or a subgame. `None` in any other game, and in a game no
    /// card of which asks ([`crate::State::record_starting_decks`]).
    fn starting_decks(self) -> Option<[u16; Seat::MAX]>;

    /// Records what [`Seating::starting_decks`] says.
    ///
    /// # Errors
    ///
    /// [`Full`] in [`crate::Small`], which has no room for it.
    fn record_starting_decks(&mut self, cards: [u16; Seat::MAX]) -> Result<(), Full>;

    /// Records that `player` has left the game.
    fn leave(&mut self, player: Seat);

    /// Whether the turn order runs the other way than it did as the game began
    /// ([`crate::State::reverse_turn_order`]). Never in a game of two seats.
    fn reversed(self) -> bool;

    /// Turns the turn order around, in a game of more than two seats.
    fn reverse(&mut self);

    /// The player after `player` in turn order among those still in the game
    /// ([`crate::State::next_player`]), or `None` if nobody is.
    #[inline]
    fn next(self, player: Seat) -> Option<Seat> {
        let mut players = self.seated();
        for gone in self.left().in_seat_order() {
            players.remove(gone);
        }
        if self.reversed() {
            players.before(player)
        } else {
            players.after(player)
        }
    }

    /// The members of `players` in turn order from `first`
    /// ([`crate::State::players_in_turn_order_from`]).
    #[inline]
    fn in_turn_order(self, players: PlayerSet, first: Seat) -> impl Iterator<Item = Seat> + Clone {
        players.in_order(first, self.reversed())
    }
}

/// [`crate::Small`]'s seating: two players, both always in the game. A game of two ends the
/// moment either player leaves it, so nobody is ever recorded as having left.
impl Seating for () {
    #[inline]
    fn dealt(seats: u8) {
        debug_assert_eq!(seats, 2, "Small seats two players");
    }

    #[inline]
    fn seated(self) -> PlayerSet {
        PlayerSet::seats(2)
    }

    #[inline]
    fn left(self) -> PlayerSet {
        PlayerSet::NOBODY
    }

    #[inline]
    fn lost(self) -> PlayerSet {
        PlayerSet::NOBODY
    }

    fn record_loss(&mut self, _player: Seat) {
        panic!("a game of two ends when a player loses, so Small records no loss");
    }

    #[inline]
    fn began_with(self) -> u8 {
        2
    }

    #[inline]
    fn set_began_with(&mut self, players: u8) {
        debug_assert_eq!(players, 2, "Small seats two players");
    }

    #[inline]
    fn for_new_game(self) -> Self {}

    #[inline]
    fn starting_decks(self) -> Option<[u16; Seat::MAX]> {
        None
    }

    fn record_starting_decks(&mut self, _cards: [u16; Seat::MAX]) -> Result<(), Full> {
        Err(Full::here())
    }

    fn leave(&mut self, _player: Seat) {
        panic!("a game of two ends when a player leaves, so Small records no departure");
    }

    #[inline]
    fn reversed(self) -> bool {
        false
    }

    /// Nothing: with two players, the next in turn order is the other one either way.
    #[inline]
    fn reverse(&mut self) {}

    /// The other of the two seats, both always in the game.
    #[inline]
    fn next(self, player: Seat) -> Option<Seat> {
        Some(Seat::ALL[player.index() ^ 1])
    }

    /// `first`, then the other of the two seats, as many as are in `players`.
    #[inline]
    fn in_turn_order(self, players: PlayerSet, first: Seat) -> impl Iterator<Item = Seat> + Clone {
        [first, Seat::ALL[first.index() ^ 1]]
            .into_iter()
            .filter(move |&player| players.contains(player))
    }
}

/// [`crate::Large`]'s seating: the players dealt in, those of them who have left, how
/// many players began the current game, and which way its turn order runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LargeSeating {
    seated: PlayerSet,
    left: PlayerSet,
    lost: PlayerSet,
    began_with: u8,
    /// [`Seating::starting_decks`].
    starting_decks: Option<[u16; Seat::MAX]>,
    /// [`Seating::reversed`].
    reversed: bool,
}

/// Two players, as [`crate::Small`] seats them: the seating of a game widened from it.
impl Default for LargeSeating {
    fn default() -> Self {
        LargeSeating::dealt(2)
    }
}

/// Nothing for the seating of a game of two in which nobody has left, so such a game hashes
/// as it did before games kept their seating.
impl Hash for LargeSeating {
    fn hash<H: Hasher>(&self, h: &mut H) {
        if *self != LargeSeating::default() {
            self.seated.hash(h);
            self.left.hash(h);
            if !self.lost.is_empty() {
                self.lost.hash(h);
            }
            if u32::from(self.began_with) != self.seated.count() {
                self.began_with.hash(h);
            }
            if let Some(cards) = self.starting_decks {
                cards.hash(h);
            }
            if self.reversed {
                self.reversed.hash(h);
            }
        }
    }
}

impl Seating for LargeSeating {
    fn dealt(seats: u8) -> Self {
        assert!(
            (1..=Seat::MAX).contains(&usize::from(seats)),
            "a game seats 1 to {} players",
            Seat::MAX
        );
        LargeSeating {
            seated: PlayerSet::seats(usize::from(seats)),
            left: PlayerSet::NOBODY,
            lost: PlayerSet::NOBODY,
            began_with: seats,
            starting_decks: None,
            reversed: false,
        }
    }

    #[inline]
    fn seated(self) -> PlayerSet {
        self.seated
    }

    #[inline]
    fn left(self) -> PlayerSet {
        self.left
    }

    #[inline]
    fn lost(self) -> PlayerSet {
        self.lost
    }

    fn record_loss(&mut self, player: Seat) {
        debug_assert!(self.seated.contains(player), "only a seated player loses");
        self.lost.insert(player);
    }

    #[inline]
    fn began_with(self) -> u8 {
        self.began_with
    }

    #[inline]
    fn set_began_with(&mut self, players: u8) {
        self.began_with = players;
    }

    fn for_new_game(self) -> Self {
        let mut players = self.seated;
        for gone in self.left.in_seat_order() {
            players.remove(gone);
        }
        let began_with = u8::try_from(players.count()).expect("a player count fits in u8");
        LargeSeating {
            seated: self.seated,
            left: self.left,
            lost: PlayerSet::NOBODY,
            began_with,
            starting_decks: None,
            // A new game has the default turn order (see CR 103.1).
            reversed: false,
        }
    }

    #[inline]
    fn starting_decks(self) -> Option<[u16; Seat::MAX]> {
        self.starting_decks
    }

    fn record_starting_decks(&mut self, cards: [u16; Seat::MAX]) -> Result<(), Full> {
        self.starting_decks = Some(cards);
        Ok(())
    }

    fn leave(&mut self, player: Seat) {
        debug_assert!(self.seated.contains(player), "only a seated player leaves");
        self.left.insert(player);
    }

    #[inline]
    fn reversed(self) -> bool {
        self.reversed
    }

    fn reverse(&mut self) {
        self.reversed ^= self.seated.count() > 2;
    }
}

/// Feeds `h` what a slice of the entries of `table`, a table with an entry per slot, fed for
/// the slots a game of the `seated` players can use: every slot in a layout of two seats, and
/// otherwise the seated players' decks' slots and the pool's. Those of a seat nobody sits in
/// are always empty, so a game of two in [`crate::Large`] hashes the 1,024 slots it did before
/// Large seated more, and its loop check ([`crate::State::canonical_hash`]) reads no more.
#[inline]
pub(crate) fn hash_slots<L: Layout, T: Hash>(seated: PlayerSet, table: &[T], h: &mut impl Hasher) {
    if L::Slot::PLAYERS == 2 {
        table.hash(h);
        return;
    }
    let decks = seated.count() as usize * L::Slot::DECK_SLOTS;
    let (decks, pool) = (&table[..decks], &table[L::Slot::POOL..]);
    (decks.len() + pool.len()).hash(h);
    T::hash_slice(decks, h);
    T::hash_slice(pool, h);
}

/// Feeds `h` what a slice of the first entries of `table`, a table by battlefield index, fed:
/// as many as a game of the `seated` players has slots ([`hash_slots`]), past which no
/// permanent is ever listed.
#[inline]
pub(crate) fn hash_positions<L: Layout, T: Hash>(
    seated: PlayerSet,
    table: &[T],
    h: &mut impl Hasher,
) {
    if L::Slot::PLAYERS == 2 {
        table.hash(h);
        return;
    }
    let slots = seated.count() as usize * L::Slot::DECK_SLOTS + L::Slot::COUNT - L::Slot::POOL;
    table[..slots.min(table.len())].hash(h);
}

#[cfg(test)]
mod tests;
