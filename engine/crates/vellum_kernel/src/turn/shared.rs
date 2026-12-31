//! Who takes a turn: one player, or a team where teams share their turns (see [CR 805.4]): "Each team
//! takes turns rather than each player."
//!
//! [`crate::state::Turn::active`] stays one seat, the primary player of the active team
//! ([`State::primary`]). What the rules say of "the active player" holds for each of
//! [`State::active_players`]. In a game without shared turns every answer here is about one player,
//! and in [`crate::Small`] the test for it is a constant.
//!
//! Implements: CR 805.4, CR 805.8
//!
//! [CR 805.4]: https://yawgatog.com/resources/magic-rules/#R8054

use crate::ids::Seat;
use crate::layout::Layout;
use crate::player_set::PlayerSet;
use crate::state::State;

impl<L: Layout> State<L> {
    /// Whether it is the turn of `player` (see [CR 805.4a]): "The team whose turn it is is the active
    /// team."
    ///
    /// [CR 805.4a]: https://yawgatog.com/resources/magic-rules/#R8054a
    #[inline]
    pub fn is_active(&self, player: Seat) -> bool {
        self.takes_turn_with(player, self.turn.active)
    }

    /// The active player, or the players of the active team still in the game where teams share their
    /// turns. In seat order they begin with the primary player.
    #[inline]
    pub fn active_players(&self) -> PlayerSet {
        if self.shares_turns() {
            self.team(self.turn.active).intersection(self.players())
        } else {
            PlayerSet::only(self.turn.active)
        }
    }

    /// Whether `a` and `b` take their turns together: they are one player, or teammates where teams
    /// share their turns.
    #[inline]
    pub fn takes_turn_with(&self, a: Seat, b: Seat) -> bool {
        if self.shares_turns() {
            self.team(b).contains(a)
        } else {
            a == b
        }
    }

    /// `player` and whoever takes their turns with them, those who have left included, for whom the
    /// team's turn still begins and ends what waits for a turn of theirs.
    #[inline]
    pub fn turn_team(&self, player: Seat) -> PlayerSet {
        if self.shares_turns() {
            self.team(player)
        } else {
            PlayerSet::only(player)
        }
    }

    /// The seat that stands for `player` in the turn order and in what waits for a turn: their team's
    /// primary player where teams share their turns, and otherwise themself.
    #[inline]
    pub fn turn_taker(&self, player: Seat) -> Seat {
        if self.shares_turns() {
            self.primary(player)
        } else {
            player
        }
    }

    /// Whose turns an effect on each of `players` adds, skips or controls, each named by its
    /// [`State::turn_taker`] (see [CR 805.8]): "If a single effect causes more than one player on the
    /// same team to add or skip the same step, phase, or turn, that team adds or skips only that step,
    /// phase, or turn."
    ///
    /// [CR 805.8]: https://yawgatog.com/resources/magic-rules/#R8058
    #[inline]
    pub fn turn_takers(&self, players: PlayerSet) -> PlayerSet {
        if self.shares_turns() {
            PlayerSet::of(players.in_seat_order().map(|player| self.primary(player)))
        } else {
            players
        }
    }

    /// Whose regular turn follows one of `player`: the next player in turn order
    /// ([`State::next_player`]), or the next team's primary player where teams share their turns.
    #[inline]
    pub fn next_turn_after(&self, player: Seat) -> Seat {
        if self.shares_turns() {
            self.next_team_after(player)
        } else {
            self.next_player(player)
        }
    }

    #[cold]
    #[inline(never)]
    fn next_team_after(&self, player: Seat) -> Seat {
        let others = self.players().without_all(self.team(player));
        // Only this team is left, in a game about to end.
        (self.players_in_turn_order_from(player, others).next())
            .unwrap_or_else(|| self.primary(player))
    }

    /// `player` has left the game. Where teams share their turns, the next member of their team in
    /// seat order becomes its primary player, so the turn under way goes on as the team's, and what
    /// `player` stood for passes to that member: the starting team's first turn, extra turns, skipped
    /// steps and turns, and control of the team's next turn. See [CR 805.8]: "If an effect gives a
    /// player an extra turn or adds a phase or step to that player's turn, that player's team takes
    /// the extra turn, phase, or step."
    ///
    /// Nothing happens if the whole team has left (see CR 800.4j).
    ///
    /// [CR 805.8]: https://yawgatog.com/resources/magic-rules/#R8058
    #[cold]
    #[inline(never)]
    pub fn pass_on_turns_of_departed(&mut self, player: Seat) {
        if !self.shares_turns() || self.teammates_of(player).is_empty() {
            return;
        }
        let primary = self.primary(player);
        for seat in [&mut self.turn.active, &mut self.turn.starting_player] {
            if *seat == player {
                *seat = primary;
            }
        }
        self.effects.pass_on_turns(player, primary);
    }
}
