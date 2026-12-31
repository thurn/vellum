//! How many turns of the game each player has begun.
//!
//! In a game whose turns only follow the turn order, the turn's number, the starting player
//! and the number of players say it. An extra turn, a skipped turn or a player who left makes
//! the count differ, so [`TurnsBegun`] keeps only that difference. It is zero for a position
//! set up at a later turn, and is written only in a game with a card that asks
//! ([`Capability::TurnsBegun`]).
//!
//! It also keeps which players have begun an extra turn, which the count cannot say: a player
//! who skips one turn and takes an extra one has begun as many as the turn order gives. That is
//! written only in a game with a card that asks it ([`Capability::BegunExtraTurn`]).
//!
//! Implements: none. Counts the turns that [`State::begin_turn`] begins.

use std::hash::{Hash, Hasher};

use crate::ids::Seat;
use crate::invariants::{Violation, check};
use crate::layout::{Layout, Table};
use crate::object::Flag;
use crate::player_set::PlayerSet;
use crate::state::State;
use crate::table::{Capability, GameTable};
use crate::trackers::TurnFlag;

/// For each player, the turns they began beyond the turns that the turn order alone gives
/// them, negative where they began fewer. The bounds of the byte hold it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct TurnsBegun<L: Layout> {
    beyond: L::PerPlayer<i8>,
    /// Who has begun an extra turn this game.
    extra: PlayerSet,
}

impl Copy for TurnsBegun<crate::layout::Small> {}

impl<L: Layout> Default for TurnsBegun<L> {
    fn default() -> Self {
        TurnsBegun {
            beyond: Table::filled(0),
            extra: PlayerSet::NOBODY,
        }
    }
}

/// Nothing while no turn has differed from the turn order, as in every game with no card that
/// asks.
impl<L: Layout> Hash for TurnsBegun<L> {
    fn hash<H: Hasher>(&self, h: &mut H) {
        if !self.is_empty() {
            4u8.hash(h);
            self.beyond.iter().for_each(|n| n.hash(h));
        }
        if !self.extra.is_empty() {
            (5u8, self.extra).hash(h);
        }
    }
}

impl<L: Layout> TurnsBegun<L> {
    fn is_empty(&self) -> bool {
        self.beyond.iter().all(|&n| n == 0)
    }

    /// Notes that the players of `team` began an extra turn. Out of line: only a game with a card
    /// that asks calls it.
    #[cold]
    #[inline(never)]
    pub(crate) fn note_extra(&mut self, team: PlayerSet) {
        self.extra = self.extra.union(team);
    }

    pub(crate) fn relayout<M: Layout>(&self) -> TurnsBegun<M> {
        TurnsBegun {
            beyond: crate::relayout::per_player(&self.beyond, |&n| n, || 0),
            extra: self.extra,
        }
    }

    /// Its invariant: empty in a game with no card that asks.
    pub(crate) fn check(&self, t: &GameTable) -> Result<(), Violation> {
        check(
            self.is_empty() || t.can(Capability::TurnsBegun),
            "turns counted in a game with no card that asks how many a player began",
            None,
        )?;
        check(
            self.extra.is_empty() || t.can(Capability::BegunExtraTurn),
            "an extra turn noted in a game with no card that asks who began one",
            None,
        )
    }
}

impl<L: Layout> State<L> {
    /// Notes each player who has no cards in hand as the turn begins
    /// ([`TurnFlag::BeganEmptyHanded`]).
    #[cold]
    #[inline(never)]
    pub(crate) fn note_empty_hands(&mut self, t: &GameTable) {
        for player in self.players().in_seat_order() {
            if self.hand_size(player) == 0 {
                self.flag_turn(t, TurnFlag::BeganEmptyHanded, player);
            }
        }
    }

    /// Records what a card of the game asks about the start of the turn: each player's life total
    /// (see [CR 119.3](https://yawgatog.com/resources/magic-rules/#R1193)) and how many untapped
    /// lands each controls and which permanents are untapped, read before anything untaps.
    #[cold]
    #[inline(never)]
    pub fn note_turn_start(&mut self, t: &GameTable) {
        if t.can(Capability::BeganLife) {
            for player in self.players().in_seat_order() {
                let life = self.player(player).life();
                self.trackers.note_began_life(player, life);
            }
        }
        if t.can(Capability::BeganUntappedLands) {
            for player in self.players().in_seat_order() {
                let lands = (self.battlefield().iter())
                    .filter(|&&slot| {
                        self.controller(slot) == player
                            && !self.object(slot).is_tapped()
                            && self.types(t, slot).intersects(vellum_card::Types::LAND)
                    })
                    .count();
                let lands = u8::try_from(lands).unwrap_or(u8::MAX);
                self.trackers
                    .note_began_untapped_lands(player, lands.into());
            }
            // A permanent that is phased out is treated as though it doesn't exist (see CR 702.26b).
            for slot in self.phased_out.iter() {
                (self.object_mut(slot).flags).set(Flag::BeganTurnUntapped, false);
            }
            for index in 0..self.battlefield().len() {
                let slot = self.battlefield()[index];
                let untapped = !self.object(slot).is_tapped();
                (self.object_mut(slot).flags).set(Flag::BeganTurnUntapped, untapped);
            }
        }
    }

    /// Whether the permanent in `slot` was on the battlefield and untapped as this turn began, in a
    /// game with [`Capability::BeganUntappedLands`]. One that entered since was not.
    #[inline]
    pub fn began_turn_untapped(&self, slot: L::Slot) -> bool {
        self.object(slot).flags.has(Flag::BeganTurnUntapped)
    }

    /// The player's life total as this turn began, in a game with
    /// [`Capability::BeganLife`].
    #[inline]
    pub fn life_as_turn_began(&self, player: Seat) -> L::Life {
        self.trackers.began_life(player)
    }

    /// How many untapped lands the player controlled as this turn began, in a game with
    /// [`Capability::BeganUntappedLands`].
    #[inline]
    pub fn untapped_lands_as_turn_began(&self, player: Seat) -> u8 {
        let lands: u64 = self.trackers.began_untapped_lands(player).into();
        u8::try_from(lands).unwrap_or(u8::MAX)
    }

    /// Notes who is the monarch as the turn begins, if anyone is ([`TurnFlag::BeganAsMonarch`]).
    #[cold]
    #[inline(never)]
    pub(crate) fn note_monarch(&mut self, t: &GameTable) {
        if let Some(monarch) = self.holder(vellum_card::PlayerDesignation::Monarch) {
            self.flag_turn(t, TurnFlag::BeganAsMonarch, monarch);
        }
    }

    /// The turns of the game `player` has begun, this one included: extra turns count, and a
    /// skipped turn does not. Right only in a game with [`Capability::TurnsBegun`].
    pub fn turns_begun(&self, player: Seat) -> u16 {
        let player = self.turn_seat(player);
        let players = self.turn_seats().count();
        let after = (self.turn_place(player) + players
            - self.turn_place(self.turn.starting_player))
            % players;
        let number = usize::from(self.turn.number);
        let by_order = (number + players - 1 - after) / players;
        let by_order = i64::try_from(by_order).unwrap_or(i64::MAX);
        let begun = by_order.saturating_add(i64::from(self.turns_begun.beyond[player.index()]));
        u16::try_from(begun.max(0)).unwrap_or(u16::MAX)
    }

    /// Whether `player` has begun an extra turn this game (see CR 500.7). Right only in a game
    /// with [`Capability::BegunExtraTurn`].
    pub fn has_begun_extra_turn(&self, player: Seat) -> bool {
        self.turns_begun.extra.contains(player)
    }

    /// The seat that counts the turns of `player`: their own, or the first of their team's where
    /// teams share their turns, whoever of the team has left.
    fn turn_seat(&self, player: Seat) -> Seat {
        (self.turn_team(player).in_seat_order().next()).unwrap_or(player)
    }

    /// Each [`State::turn_seat`] of the game in seat order.
    fn turn_seats(&self) -> impl Iterator<Item = Seat> + '_ {
        (self.seated().in_seat_order()).filter(|&seat| self.turn_seat(seat) == seat)
    }

    /// Where the turns of `player` come in a round that begins at the first seat.
    fn turn_place(&self, player: Seat) -> usize {
        let seat = self.turn_seat(player);
        self.turn_seats().take_while(|&other| other != seat).count()
    }

    /// Notes the turn that just began, if it is another player's than the turn order alone
    /// would give. Out of line: only a game with a card that asks calls it.
    #[cold]
    #[inline(never)]
    pub(crate) fn note_turn_begun(&mut self) {
        let start = self.turn_place(self.turn.starting_player);
        let place = (start + usize::from(self.turn.number) - 1) % self.turn_seats().count();
        let in_order = (self.turn_seats().nth(place)).map_or(0, Seat::index);
        let active = self.turn_seat(self.turn.active).index();
        if in_order != active {
            let beyond = self.turns_begun.beyond.as_mut_slice();
            beyond[active] = beyond[active].saturating_add(1);
            beyond[in_order] = beyond[in_order].saturating_sub(1);
        }
    }
}
