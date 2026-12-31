//! Seating: who was dealt into a game and who has left it, which [`crate::State::players`] and
//! [`crate::State::seated`] read.
//!
//! Implements: none. Records the seats of a game for the rules of leaving it.

use std::hash::{Hash, Hasher};

use vellum_card::OneAtATime;

use crate::fixed::Full;
use crate::format::{TeamHands, TeamRules, Teams};
use crate::ids::{Seat, SlotId};
use crate::layout::{Item, Layout};
use crate::player_set::PlayerSet;

mod starting_decks;

/// A layout's record of the seats of a game ([`crate::Layout::Seating`]): who was dealt in,
/// and who of them has left the game since.
pub trait Seating: Item + Copy + Default {
    /// The record of a game dealt to the first `seats` seats, on the format's `teams`, none of
    /// whom has left.
    fn dealt(seats: u8, teams: &Teams) -> Self;

    /// Who is on whose team, the same for the whole game.
    fn teams(self) -> TeamTable;

    /// Records [`Seating::teams`], used when copying seating across layouts.
    fn set_teams(&mut self, teams: TeamTable);

    /// The team of `player`: they and their teammates, those who have left included.
    #[inline]
    fn team(self, player: Seat) -> PlayerSet {
        self.teams().of[player.index()]
    }

    /// The players still in the game ([`crate::State::players`]).
    #[inline]
    fn players(self) -> PlayerSet {
        self.seated().without_all(self.left())
    }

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
    /// ([`crate::State::next_player`]), or `None` if nobody is. Where teams share their turns, the
    /// next member of the same team comes first, and the next team's first member after the last.
    #[inline]
    fn next(self, player: Seat) -> Option<Seat> {
        let players = self.players();
        if self.reversed() {
            let teams = self.teams();
            if teams.shares_turns() {
                return teams.next_reversed(players, player);
            }
            players.before(player)
        } else {
            players.after(player)
        }
    }

    /// The members of `players` in turn order from `first`
    /// ([`crate::State::players_in_turn_order_from`]). Where teams share their turns, they go team
    /// by team from the team of `first`, each team in seat order.
    #[inline]
    fn in_turn_order(self, players: PlayerSet, first: Seat) -> impl Iterator<Item = Seat> + Clone {
        let (teams, reversed) = (self.teams(), self.reversed());
        let mirrored = reversed && teams.shares_turns();
        let (players, first) = if teams.shares_turns() {
            teams.walked_from_team(players, first, reversed)
        } else {
            (players, first)
        };
        OneAtATime(players.in_order(first, reversed).map(move |seat| {
            if mirrored { teams.mirrored(seat) } else { seat }
        }))
    }
}

/// Who is on whose team and what teams share, from the format's [`Teams`]. A state can't reach its
/// format, so its seating keeps this. In a game without teams each player is a team of one and
/// every option is off ([`TeamTable::ALONE`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TeamTable {
    /// The whole team of each seat, with the seat itself.
    of: [PlayerSet; Seat::MAX],
    /// The players whose loss is their team's.
    leaders: PlayerSet,
    /// The options below, a bit for each.
    flags: u8,
}

impl TeamTable {
    const SHARED_TURNS: u8 = 1;
    const SHARED_TOTALS: u8 = 1 << 1;
    const NEIGHBORS_SEE_HANDS: u8 = 1 << 2;
    const TEAM_SEES_HANDS: u8 = 1 << 3;
    const OPEN_HANDS: u8 = Self::NEIGHBORS_SEE_HANDS | Self::TEAM_SEES_HANDS;

    /// The teams of a game without teams.
    pub(crate) const ALONE: TeamTable = {
        let mut of = [PlayerSet::NOBODY; Seat::MAX];
        let mut seat = 0;
        while seat < Seat::MAX {
            of[seat] = PlayerSet::from_bits(1 << seat);
            seat += 1;
        }
        TeamTable {
            of,
            leaders: PlayerSet::NOBODY,
            flags: 0,
        }
    };

    /// The teams of the first `seats` seats.
    fn dealt(seats: u8, teams: &Teams) -> TeamTable {
        let Teams::Of(rules) = teams else {
            return TeamTable::ALONE;
        };
        let TeamRules {
            of_seat,
            shared_turns,
            shared_totals,
            leaders,
            hands,
            // The turn reads this one from the format ([`crate::format::Format::first_draw`]).
            first_team_skips_draw: _,
            // The game's table reads this one from the format.
            deploy_creatures: _,
        } = *rules;
        let everyone = PlayerSet::seats(usize::from(seats));
        let mut table = TeamTable {
            leaders: everyone.filter(|player| leaders[player.index()]),
            ..TeamTable::ALONE
        };
        for player in everyone.in_seat_order() {
            table.of[player.index()] =
                everyone.filter(|other| of_seat[other.index()] == of_seat[player.index()]);
        }
        if shared_turns {
            table.flags |= Self::SHARED_TURNS;
        }
        if shared_totals {
            table.flags |= Self::SHARED_TOTALS;
        }
        table.flags |= match hands {
            TeamHands::Hidden => 0,
            TeamHands::Neighbors => Self::NEIGHBORS_SEE_HANDS,
            TeamHands::All => Self::TEAM_SEES_HANDS,
        };
        table
    }

    #[inline]
    pub(crate) fn leaders(self) -> PlayerSet {
        self.leaders
    }

    #[inline]
    pub(crate) fn shares_turns(self) -> bool {
        self.flags & Self::SHARED_TURNS != 0
    }

    #[inline]
    pub(crate) fn shares_totals(self) -> bool {
        self.flags & Self::SHARED_TOTALS != 0
    }

    /// Whether some teammate sees a player's hand.
    #[inline]
    pub(crate) fn opens_hands(self) -> bool {
        self.flags & Self::OPEN_HANDS != 0
    }

    /// Whether only the teammates next to a player see their hand.
    #[inline]
    pub(crate) fn opens_hands_to_neighbors(self) -> bool {
        self.flags & Self::NEIGHBORS_SEE_HANDS != 0
    }

    /// The seat as far from the last of its team's seats as `player`'s is from the first. The members
    /// of a team that shares its turns sit together, so this turns each team around in its own seats.
    /// Reversing the whole table after it gives the teams in reversed order, each in seat order.
    #[cold]
    #[inline(never)]
    fn mirrored(self, player: Seat) -> Seat {
        let team = || self.of[player.index()].in_seat_order();
        let place = team().take_while(|&seat| seat != player).count();
        let last = team().count() - 1;
        team().nth(last - place).unwrap_or(player)
    }

    /// Each of `players` [`TeamTable::mirrored`].
    fn all_mirrored(self, players: PlayerSet) -> PlayerSet {
        PlayerSet::of(players.in_seat_order().map(|seat| self.mirrored(seat)))
    }

    /// [`Seating::next`] in reversed turn order, where teams share their turns: the later members of
    /// a team follow in seat order, and then the team that sat before it.
    #[cold]
    #[inline(never)]
    fn next_reversed(self, players: PlayerSet, player: Seat) -> Option<Seat> {
        (self.all_mirrored(players).before(self.mirrored(player))).map(|seat| self.mirrored(seat))
    }

    /// What [`Seating::in_turn_order`] walks where teams share their turns, so that the walk begins
    /// at the first seat of the team of `first`. In reversed order both are mirrored.
    #[cold]
    #[inline(never)]
    fn walked_from_team(
        self,
        players: PlayerSet,
        first: Seat,
        reversed: bool,
    ) -> (PlayerSet, Seat) {
        let first = (self.of[first.index()].in_seat_order().next()).unwrap_or(first);
        if reversed {
            (self.all_mirrored(players), self.mirrored(first))
        } else {
            (players, first)
        }
    }
}

/// [`crate::Small`]'s seating: two players, both always in the game. A game of two ends the
/// moment either player leaves it, so nobody is ever recorded as having left.
impl Seating for () {
    #[inline]
    fn dealt(seats: u8, teams: &Teams) {
        debug_assert_eq!(seats, 2, "Small seats two players");
        debug_assert_eq!(*teams, Teams::None, "a game between teams needs Large");
    }

    #[inline]
    fn teams(self) -> TeamTable {
        TeamTable::ALONE
    }

    #[inline]
    fn set_teams(&mut self, teams: TeamTable) {
        debug_assert_eq!(teams, TeamTable::ALONE, "a game between teams needs Large");
    }

    #[inline]
    fn team(self, player: Seat) -> PlayerSet {
        PlayerSet::only(player)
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
/// many players began the current game, which way its turn order runs, and their teams.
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
    /// [`Seating::teams`].
    teams: TeamTable,
}

/// Two players, as [`crate::Small`] seats them: the seating of a game widened from it.
impl Default for LargeSeating {
    fn default() -> Self {
        LargeSeating::dealt(2, &Teams::None)
    }
}

/// Nothing for the seating of a game of two in which nobody has left, so such a game hashes
/// as it did before games kept their seating.
///
/// The teams are left out of every hash: the format sets them for the whole game, so two states of
/// one game never differ in them.
impl Hash for LargeSeating {
    fn hash<H: Hasher>(&self, h: &mut H) {
        let without_teams = LargeSeating {
            teams: TeamTable::ALONE,
            ..*self
        };
        if without_teams != LargeSeating::default() {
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
    fn dealt(seats: u8, teams: &Teams) -> Self {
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
            teams: TeamTable::dealt(seats, teams),
        }
    }

    #[inline]
    fn teams(self) -> TeamTable {
        self.teams
    }

    #[inline]
    fn set_teams(&mut self, teams: TeamTable) {
        self.teams = teams;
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
        let began_with = u8::try_from(self.players().count()).expect("a player count fits in u8");
        LargeSeating {
            seated: self.seated,
            left: self.left,
            lost: PlayerSet::NOBODY,
            began_with,
            starting_decks: None,
            // A new game has the default turn order (see CR 103.1).
            reversed: false,
            teams: self.teams,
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
