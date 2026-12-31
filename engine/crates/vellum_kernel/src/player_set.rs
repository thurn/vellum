//! `PlayerSet`: a set of players.
//!
//! Implements: none. The set represents membership without an ordering.

use std::hash::{Hash, Hasher};

use crate::ids::{Seat, SlotId as _};
use crate::layout::{Layout, Number as _, UnsignedNumber as _};
use vellum_card::OneAtATime;

/// A set of players. Like a [`crate::Bitboard`] it is a set and has no order of its own:
/// the players act in turn order, which the state gives
/// ([`crate::State::players_in_turn_order`]). The state also gives the sets the rules name:
/// every player ([`crate::State::players`]), a player's opponents
/// ([`crate::State::opponents_of`]) and the defending players
/// ([`crate::State::defending_players`]).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct PlayerSet(u8);

/// The six possible defenders, whether the source attacked this turn, and whether it attacked or
/// blocked this combat.
/// Sharing one byte keeps the last-known table the same size in every game.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub(crate) struct CombatHistory(u8);

impl CombatHistory {
    const DECLARED: u8 = 1 << 7;
    const ATTACKED: u8 = 1 << 6;

    /// The history of a permanent that attacked `players` this turn: nobody, if it attacked only
    /// planeswalkers or battles. One that didn't attack has the default.
    pub(crate) fn attacking(players: PlayerSet) -> Self {
        const { assert!(Seat::MAX < 7) }
        Self(players.0 | Self::ATTACKED)
    }

    pub(crate) fn players(self) -> PlayerSet {
        PlayerSet(self.0 & !(Self::DECLARED | Self::ATTACKED))
    }

    pub(crate) fn attacked(self) -> bool {
        self.0 & Self::ATTACKED != 0
    }

    pub(crate) fn declare(&mut self) {
        self.0 |= Self::DECLARED;
    }

    pub(crate) fn declared(self) -> bool {
        self.0 & Self::DECLARED != 0
    }
}

/// A departed permanent's combat damage recipients this turn, damage recipients
/// this game, Ring-bearer designation and whether it was blocking. Two bits per seat,
/// one for the designation and one for blocking fit in one byte for two players and in the larger count for six.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct DamagedAndBearer<L: Layout>(L::Count);

impl<L: Layout> DamagedAndBearer<L> {
    const SEATS: usize = L::Slot::PLAYERS;
    const MASK: u64 = (1 << Self::SEATS) - 1;
    const RING_BEARER: u64 = 1 << (2 * Self::SEATS);
    const BLOCKING: u64 = Self::RING_BEARER << 1;

    pub(crate) fn new(
        combat: PlayerSet,
        game: PlayerSet,
        ring_bearer: bool,
        blocking: bool,
    ) -> Self {
        let bits = u64::from(combat.bits())
            | (u64::from(game.bits()) << Self::SEATS)
            | if ring_bearer { Self::RING_BEARER } else { 0 }
            | if blocking { Self::BLOCKING } else { 0 };
        Self(L::Count::try_from_u64(bits).expect("two bits per seat and two flags fit the layout"))
    }

    pub(crate) fn combat(self) -> PlayerSet {
        let bits = self.0.to_u64() & Self::MASK;
        PlayerSet::from_bits(u8::try_from(bits).expect("one bit per seat"))
    }

    pub(crate) fn game(self) -> PlayerSet {
        let bits = (self.0.to_u64() >> Self::SEATS) & Self::MASK;
        PlayerSet::from_bits(u8::try_from(bits).expect("one bit per seat"))
    }

    pub(crate) fn ring_bearer(self) -> bool {
        self.0.to_u64() & Self::RING_BEARER != 0
    }

    /// The same, of a permanent that was blocking.
    pub(crate) fn with_blocking(self) -> Self {
        Self::new(self.combat(), self.game(), self.ring_bearer(), true)
    }

    pub(crate) fn blocking(self) -> bool {
        self.0.to_u64() & Self::BLOCKING != 0
    }

    pub(crate) fn relayout<M: Layout>(self) -> DamagedAndBearer<M> {
        DamagedAndBearer::new(
            self.combat(),
            self.game(),
            self.ring_bearer(),
            self.blocking(),
        )
    }
}

/// The seat as far from the last seat as `seat` is from the first, so that walking clockwise
/// through the mirrored seats walks counterclockwise through the seats.
const fn mirror(seat: Seat) -> Seat {
    Seat::ALL[Seat::MAX - 1 - seat.index()]
}

impl PlayerSet {
    pub const NOBODY: PlayerSet = PlayerSet(0);
    /// Every seat there is ([`Seat::ALL`]), whether or not anyone sits in it.
    pub const EVERYONE: PlayerSet = PlayerSet::seats(Seat::MAX);

    /// The players `players` names.
    #[must_use]
    pub fn of(players: impl IntoIterator<Item = Seat>) -> PlayerSet {
        let mut set = PlayerSet::NOBODY;
        for player in players {
            set.insert(player);
        }
        set
    }

    /// The set as one bit for each seat, for a record with room for a number alone.
    pub(crate) const fn bits(self) -> u8 {
        self.0
    }

    /// The set that [`PlayerSet::bits`] gave as `bits`.
    pub(crate) const fn from_bits(bits: u8) -> PlayerSet {
        PlayerSet(bits)
    }

    /// The players in the first `count` seats.
    #[inline]
    pub(crate) const fn seats(count: usize) -> PlayerSet {
        PlayerSet((1 << count) - 1)
    }

    #[inline]
    pub fn only(player: Seat) -> PlayerSet {
        PlayerSet(1 << player.get())
    }

    #[inline]
    pub fn insert(&mut self, player: Seat) {
        self.0 |= 1 << player.get();
    }

    #[inline]
    pub fn remove(&mut self, player: Seat) {
        self.0 &= !(1 << player.get());
    }

    /// The players in either set.
    #[inline]
    #[must_use]
    pub const fn union(self, other: PlayerSet) -> PlayerSet {
        PlayerSet(self.0 | other.0)
    }

    /// The set without `player`.
    #[inline]
    #[must_use]
    pub fn without(mut self, player: Seat) -> PlayerSet {
        self.remove(player);
        self
    }

    /// The set without any member of `others`.
    #[inline]
    #[must_use]
    pub const fn without_all(self, others: PlayerSet) -> PlayerSet {
        PlayerSet(self.0 & !others.0)
    }

    /// The players in both sets.
    #[inline]
    #[must_use]
    pub const fn intersection(self, other: PlayerSet) -> PlayerSet {
        PlayerSet(self.0 & other.0)
    }

    #[inline]
    pub fn contains(self, player: Seat) -> bool {
        self.0 & (1 << player.get()) != 0
    }

    #[inline]
    pub fn is_empty(self) -> bool {
        self.0 == 0
    }

    #[inline]
    pub fn count(self) -> u32 {
        self.0.count_ones()
    }

    /// Whether `f` holds for some member.
    #[inline]
    pub fn any(self, f: impl Fn(Seat) -> bool) -> bool {
        self.in_seat_order().any(f)
    }

    /// The members `f` holds for.
    #[inline]
    #[must_use]
    pub fn filter(self, f: impl Fn(Seat) -> bool) -> PlayerSet {
        let mut kept = PlayerSet::NOBODY;
        for player in self.in_seat_order().filter(|&player| f(player)) {
            kept.insert(player);
        }
        kept
    }

    /// The one member, of a set that has exactly one.
    #[inline]
    pub fn sole(self) -> Option<Seat> {
        if self.count() == 1 {
            Seat::try_new(u8::try_from(self.0.trailing_zeros()).expect("a seat bit fits in u8"))
        } else {
            None
        }
    }

    /// The players clockwise from `first`: the default turn order, which an effect can reverse, so
    /// a rule about turn order asks [`crate::State::players_in_turn_order_from`] instead
    /// (see [CR 103.1](https://yawgatog.com/resources/magic-rules/#R1031)): "The game's default
    /// turn order begins with the starting player and proceeds clockwise." Clockwise is
    /// ascending seat order, so this is the members from `first`'s seat up, then from the first
    /// seat up to `first`'s. `first` need not be a member.
    #[inline]
    pub(crate) fn clockwise_from(self, first: Seat) -> impl Iterator<Item = Seat> + Clone {
        self.in_order(first, false)
    }

    /// [`PlayerSet::clockwise_from`], counterclockwise if `reversed`: the turn order of a game
    /// whose order an effect reversed ([`crate::State::reverse_turn_order`]).
    #[inline]
    pub(crate) fn in_order(
        self,
        first: Seat,
        reversed: bool,
    ) -> impl Iterator<Item = Seat> + Clone {
        // Counterclockwise from a seat is clockwise from its mirror image in the mirrored set.
        let (members, first) = if reversed {
            (self.mirrored(), mirror(first))
        } else {
            (self, first)
        };
        // The members at `first`'s seat and after it, then those before it: a rotation of the
        // bits, so the walk is one pass over the set bits.
        let shift = u32::from(first.get());
        let from = u16::from(members.0) >> shift;
        let before = u16::from(members.0) & ((1 << shift) - 1);
        let rotated = from | (before << (u32::from(Seat::P5.get()) + 1 - shift));
        OneAtATime(Members(rotated).map(move |i| {
            let seat = i + first.index();
            let seat = Seat::ALL[if seat < Seat::MAX {
                seat
            } else {
                seat - Seat::MAX
            }];
            if reversed { mirror(seat) } else { seat }
        }))
    }

    /// The first member after `player` in turn order, wrapping around to the first seat, or
    /// `None` for an empty set. `player` need not be a member: the next of a set without them
    /// is who would follow their seat.
    #[inline]
    pub(crate) fn after(self, player: Seat) -> Option<Seat> {
        let shift = u32::from(player.get()) + 1;
        let later = u32::from(self.0) >> shift << shift;
        let next = if later == 0 { u32::from(self.0) } else { later };
        (next != 0).then(|| Seat::ALL[next.trailing_zeros() as usize])
    }

    /// The first member counterclockwise from `player`, as [`PlayerSet::after`] is the first
    /// clockwise.
    pub(crate) fn before(self, player: Seat) -> Option<Seat> {
        self.mirrored().after(mirror(player)).map(mirror)
    }

    /// The set with each member's seat replaced by its [`mirror`].
    const fn mirrored(self) -> PlayerSet {
        PlayerSet(self.0.reverse_bits() >> (u8::BITS as usize - Seat::MAX))
    }

    /// The set by seat, the order a decision lists players in and a record keeps them in.
    ///
    /// As with object candidates ([`crate::decision::Candidates`]), a
    /// `Choice` is an index into candidates listed this way, and the events of one
    /// simultaneous happening are written in it, so saves and recorded rollouts depend on
    /// it. Use it to list players, and otherwise only where the result is the same whatever
    /// order they come in, with a comment that says why. Players who act in turn take
    /// [`crate::State::players_in_turn_order`].
    #[inline]
    pub fn in_seat_order(self) -> Seats {
        Seats(Members(u16::from(self.0)))
    }

    /// Feeds `h` what an array of one flag for each of the first two seats fed, then the set
    /// itself only if it holds a later seat: a record that was such an array before games
    /// seated more players hashes as it did.
    #[inline]
    pub(crate) fn hash_as_flags<H: Hasher>(self, h: &mut H) {
        [self.contains(Seat::P0), self.contains(Seat::P1)].hash(h);
        if self.0 >> 2 != 0 {
            self.0.hash(h);
        }
    }
}

/// The indices of the set bits, lowest first.
#[derive(Clone)]
struct Members(u16);

impl Iterator for Members {
    type Item = usize;

    #[inline]
    fn next(&mut self) -> Option<usize> {
        if self.0 == 0 {
            return None;
        }
        let i = self.0.trailing_zeros() as usize;
        self.0 &= self.0 - 1;
        Some(i)
    }
}

/// The members of a [`PlayerSet`] by seat ([`PlayerSet::in_seat_order`]).
#[derive(Clone)]
pub struct Seats(Members);

impl Iterator for Seats {
    type Item = Seat;

    #[inline]
    fn next(&mut self) -> Option<Seat> {
        self.0.next().map(|i| Seat::ALL[i])
    }
}

#[cfg(test)]
mod tests {
    use super::PlayerSet;
    use crate::ids::Seat;

    #[test]
    fn players_act_in_turn_order_from_the_first() {
        let order = |who: PlayerSet, first| who.clockwise_from(first).collect::<Vec<_>>();
        let everyone = PlayerSet::seats(2);
        assert_eq!(order(everyone, Seat::P1), [Seat::P1, Seat::P0]);
        assert_eq!(order(everyone.without(Seat::P1), Seat::P1), [Seat::P0]);
        let mut who = PlayerSet::NOBODY;
        assert_eq!(order(who, Seat::P0), []);
        who.insert(Seat::P1);
        assert!(who.contains(Seat::P1) && !who.contains(Seat::P0));
        assert_eq!(who, PlayerSet::only(Seat::P1));
    }

    #[test]
    fn turn_order_wraps_around_every_seat_from_the_first() {
        let order = |who: PlayerSet, first| who.clockwise_from(first).collect::<Vec<_>>();
        let four = PlayerSet::seats(4);
        assert_eq!(
            order(four, Seat::P2),
            [Seat::P2, Seat::P3, Seat::P0, Seat::P1]
        );
        // A player who is not in the set is skipped, and may be where the walk starts.
        let without = four.without(Seat::P1);
        assert_eq!(order(without, Seat::P1), [Seat::P2, Seat::P3, Seat::P0]);
        assert_eq!(order(without, Seat::P3), [Seat::P3, Seat::P0, Seat::P2]);
        let six = PlayerSet::seats(Seat::MAX);
        assert_eq!(order(six, Seat::P5)[..2], [Seat::P5, Seat::P0]);
        assert_eq!(order(six, Seat::P0), Seat::ALL);
    }

    #[test]
    fn the_next_member_wraps_around() {
        let four = PlayerSet::seats(4);
        assert_eq!(four.after(Seat::P0), Some(Seat::P1));
        assert_eq!(four.after(Seat::P3), Some(Seat::P0));
        let without = four.without(Seat::P2);
        assert_eq!(without.after(Seat::P1), Some(Seat::P3));
        // From a seat outside the set, the next member after that seat.
        assert_eq!(without.after(Seat::P2), Some(Seat::P3));
        assert_eq!(PlayerSet::only(Seat::P1).after(Seat::P1), Some(Seat::P1));
        assert_eq!(PlayerSet::NOBODY.after(Seat::P0), None);
        assert_eq!(PlayerSet::seats(2).after(Seat::P1), Some(Seat::P0));
    }

    #[test]
    fn a_set_answers_without_an_order() {
        let everyone = PlayerSet::seats(2);
        assert_eq!(everyone.count(), 2);
        assert_eq!(everyone.sole(), None);
        assert_eq!(PlayerSet::NOBODY.sole(), None);
        assert!(PlayerSet::NOBODY.is_empty());
        assert_eq!(everyone.without(Seat::P0).sole(), Some(Seat::P1));
        assert!(everyone.any(|player| player == Seat::P1));
        assert_eq!(
            everyone.filter(|player| player == Seat::P0),
            PlayerSet::only(Seat::P0)
        );
        assert_eq!(
            everyone.in_seat_order().collect::<Vec<_>>(),
            [Seat::P0, Seat::P1]
        );
    }
}
