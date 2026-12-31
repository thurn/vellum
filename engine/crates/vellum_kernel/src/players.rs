//! The players of a game, as the rules name them: sets and orders, never "the other player"
//! (the crate's contract, "Players"). Each answer holds for any number of players, and a
//! caller that asks one of these needs no change when a game seats more.
//!
//! Implements: none. The queries read player sets and order from the game state.

use vellum_card::Zone;

use crate::bitboard::Bitboard;
use crate::decision::Outcome;
use crate::ids::Seat;
use crate::layout::{Item, Layout, Seating as _, Table};
use crate::player_set::PlayerSet;
use crate::state::{AttackTarget, State, ZoneKey};

impl<L: Layout> State<L> {
    /// Every player still in the game (see [CR 102.1]): "A player is one of the people in the
    /// game."
    ///
    /// In a game of more than two players some leave before the game ends (see [CR 104.3a]: "A
    /// player who concedes leaves the game immediately"), and this leaves them out. A game of
    /// two ends when either player leaves, so there it is always both.
    ///
    /// [CR 102.1]: https://yawgatog.com/resources/magic-rules/#R1021
    /// [CR 104.3a]: https://yawgatog.com/resources/magic-rules/#R1043a
    #[inline]
    pub fn players(&self) -> PlayerSet {
        self.seating.players()
    }

    /// Every player dealt into the game, those who have left it included: for what reads a
    /// player's last known information after they left (see [CR 800.4i]): "the effect uses the
    /// last known information about that player before they left the game."
    ///
    /// [CR 800.4i]: https://yawgatog.com/resources/magic-rules/#R8004i
    #[inline]
    pub fn seated(&self) -> PlayerSet {
        self.seating.seated()
    }

    /// How many players began the current game: the table's seat count in a main game, or the
    /// number of remaining players when a subgame (see [CR 730.2]) or restarted game (see
    /// [CR 728.1]) began (see [CR 100.1a]: "A two-player game is a game that begins with only
    /// two players.").
    ///
    /// [CR 100.1a]: https://yawgatog.com/resources/magic-rules/#R1001a
    /// [CR 728.1]: https://yawgatog.com/resources/magic-rules/#R7281
    /// [CR 730.2]: https://yawgatog.com/resources/magic-rules/#R7302
    #[inline]
    pub fn starting_player_count(&self) -> u8 {
        self.seating.began_with()
    }

    /// Whether any player has left the game. Always false in [`crate::Small`], whose seating
    /// records no departure, so a test of it there compiles to nothing: what only a game with a
    /// departed player does sits behind it (see [CR 800.4]): "multiplayer games can continue
    /// after one or more players have left the game."
    ///
    /// [CR 800.4]: https://yawgatog.com/resources/magic-rules/#R8004
    #[inline]
    pub fn has_departures(&self) -> bool {
        !self.seating.left().is_empty()
    }

    /// Records that `player` has left the game, so that they are no longer among
    /// [`State::players`] (see [CR 800.4a]): "When a player leaves the game, all objects ... owned
    /// by that player leave the game". What else leaving does is the rules' to do.
    ///
    /// # Panics
    ///
    /// In [`crate::Small`], whose game of two ends instead.
    ///
    /// [CR 800.4a]: https://yawgatog.com/resources/magic-rules/#R8004a
    #[cold]
    pub fn mark_left(&mut self, player: Seat) {
        self.seating.leave(player);
        // "+1/+0 for each opponent you have" counts one fewer.
        self.flags.derived_dirty = true;
    }

    /// The opponents of `player` (see [CR 102.2]): "In a two-player game, a player's opponent is the
    /// other player."
    ///
    /// With more players and no teams it is every other player still in the game. Between teams,
    /// "the player's opponents are all players not on their team" (see [CR 102.3]).
    ///
    /// [CR 102.2]: https://yawgatog.com/resources/magic-rules/#R1022
    /// [CR 102.3]: https://yawgatog.com/resources/magic-rules/#R1023
    #[inline]
    pub fn opponents_of(&self, player: Seat) -> PlayerSet {
        self.players().without_all(self.team(player))
    }

    /// The team of `player`: they and their teammates, those who have left the game included (see
    /// [CR 102.3]): "a player's teammates are the other players on their team". It is `player`
    /// alone in a game without teams.
    ///
    /// [CR 102.3]: https://yawgatog.com/resources/magic-rules/#R1023
    #[inline]
    pub fn team(&self, player: Seat) -> PlayerSet {
        self.seating.team(player)
    }

    /// The teammates of `player` still in the game, without `player`.
    #[inline]
    pub fn teammates_of(&self, player: Seat) -> PlayerSet {
        self.team(player)
            .intersection(self.players())
            .without(player)
    }

    /// Whether `a` and `b` are on different teams, whether or not either has left the game
    /// ([`State::opponents_of`]).
    #[inline]
    pub fn are_opponents(&self, a: Seat, b: Seat) -> bool {
        !self.team(a).contains(b)
    }

    /// Who acts for the team of `player` where one player does (see [CR 805.2]): "Within each team,
    /// the player seated in the rightmost seat from that team's perspective is the primary player."
    /// The turn order goes to the left in ascending seat order, so it is the first of the team's
    /// seats whose player is still in the game. If the whole team has left, it is `player`.
    ///
    /// [CR 805.2]: https://yawgatog.com/resources/magic-rules/#R8052
    #[inline]
    pub fn primary(&self, player: Seat) -> Seat {
        self.team(player)
            .intersection(self.players())
            .in_seat_order()
            .next()
            .unwrap_or(player)
    }

    /// The players whose loss is their team's loss (see [CR 104.3i]: "a team loses the game if
    /// its emperor loses the game.").
    ///
    /// [CR 104.3i]: https://yawgatog.com/resources/magic-rules/#R1043i
    #[inline]
    pub fn leaders(&self) -> PlayerSet {
        self.seating.teams().leaders()
    }

    /// The players whose life total and poison counters are those of `player`: `player`, and their
    /// teammates still in the game where the team shares them (see [CR 810.9a]): "that cost or
    /// effect uses the team's life total instead."
    ///
    /// [CR 810.9a]: https://yawgatog.com/resources/magic-rules/#R8109a
    #[inline]
    pub fn sharing_totals(&self, player: Seat) -> PlayerSet {
        let alone = PlayerSet::only(player);
        if self.shares_totals() {
            alone.union(self.teammates_of(player))
        } else {
            alone
        }
    }

    /// Who loses the game if `player` does: `player`, and with them their teammates still in the
    /// game if the team wins and loses together (see [CR 810.8a]: "If either player on a team loses
    /// the game, the team loses the game.") or `player` leads it (see [CR 104.3i]: "a team loses the
    /// game if its emperor loses the game.").
    ///
    /// [CR 104.3i]: https://yawgatog.com/resources/magic-rules/#R1043i
    /// [CR 810.8a]: https://yawgatog.com/resources/magic-rules/#R8108a
    #[inline]
    pub fn lose_together(&self, player: Seat) -> PlayerSet {
        let alone = PlayerSet::only(player);
        let teams = self.seating.teams();
        if teams.shares_totals() || teams.leaders().contains(player) {
            alone.union(self.teammates_of(player))
        } else {
            alone
        }
    }

    /// The teammates still in the game who may look at the hand of `player` (see [CR 808.5]):
    /// "Teammates may review each other's hands and discuss strategies at any time." Where only
    /// neighbors may (see [CR 811.5]: "Teammates can't review each other's hands unless they are
    /// sitting next to each other."), two teammates sit next to each other when nobody still in the
    /// game sits between them.
    ///
    /// [CR 808.5]: https://yawgatog.com/resources/magic-rules/#R8085
    /// [CR 811.5]: https://yawgatog.com/resources/magic-rules/#R8115
    #[inline]
    pub fn sees_hand_of(&self, player: Seat) -> PlayerSet {
        let teams = self.seating.teams();
        if !teams.opens_hands() {
            PlayerSet::NOBODY
        } else if teams.opens_hands_to_neighbors() {
            let beside = [true, false].map(|left| self.seated_beside(player, left));
            PlayerSet::of(beside.into_iter().flatten()).intersection(self.team(player))
        } else {
            self.teammates_of(player)
        }
    }

    /// Whether teams take turns, have priority, attack and block together (see [CR 805.1]): "Some
    /// multiplayer games between teams use the shared team turns option."
    ///
    /// [CR 805.1]: https://yawgatog.com/resources/magic-rules/#R8051
    #[inline]
    pub fn shares_turns(&self) -> bool {
        self.seating.teams().shares_turns()
    }

    /// Whether teammates share one life total and their poison counters, and win and lose together
    /// (see [CR 810.8a]): "Players win and lose the game only as a team, not as individuals."
    ///
    /// [CR 810.8a]: https://yawgatog.com/resources/magic-rules/#R8108a
    #[inline]
    pub fn shares_totals(&self) -> bool {
        self.seating.teams().shares_totals()
    }

    /// Whether some teammates may look at each other's hands ([`State::sees_hand_of`]).
    #[inline]
    pub fn opens_hands(&self) -> bool {
        self.seating.teams().opens_hands()
    }

    /// The result after a loss, `remaining` being the players still in the game who do not lose now
    /// ([`State::players`] leaves out those who left earlier). There is none while two of them are on
    /// different teams, and the game goes on without the losers (see [CR 104.2a]: "A player still in
    /// the game wins the game if that player's opponents have all left the game."). Otherwise the
    /// first of them in seat order wins for their team ([`State::winners`]). Without teams that is
    /// the one player left. If nobody remains it is a draw (see [CR 104.4a]: "If all the players
    /// remaining in a game lose simultaneously, the game is a draw.").
    ///
    /// [CR 104.2a]: https://yawgatog.com/resources/magic-rules/#R1042a
    /// [CR 104.4a]: https://yawgatog.com/resources/magic-rules/#R1044a
    #[inline]
    pub fn outcome_after_loss(&self, remaining: PlayerSet) -> Option<Outcome> {
        let Some(first) = remaining.in_seat_order().next() else {
            return Some(Outcome::Draw);
        };
        remaining
            .without_all(self.team(first))
            .is_empty()
            .then_some(Outcome::Win(first))
    }

    /// The players who won the game: the whole team of the player that [`State::outcome`] names,
    /// with those who had lost (see [CR 104.2c]): "Each player on the winning team wins the game,
    /// even if one or more of those players had previously lost that game." Nobody while the game
    /// goes on, and nobody in a game that ended otherwise.
    ///
    /// [CR 104.2c]: https://yawgatog.com/resources/magic-rules/#R1042c
    #[inline]
    pub fn winners(&self) -> PlayerSet {
        match self.outcome() {
            Some(Outcome::Win(winner)) => self.team(winner),
            _ => PlayerSet::NOBODY,
        }
    }

    /// The player after `player` in turn order (see [CR 103.1]): "The game's default turn order begins
    /// with the starting player and proceeds clockwise." It is who takes the next turn, and who
    /// receives priority when `player` passes it (see [CR 117.3d]): "Then the next player in turn order
    /// receives priority."
    ///
    /// Clockwise is ascending seat order, wrapping around, and an effect may have reversed the
    /// order ([`State::reverse_turn_order`]). At a table of two that is the other
    /// player. With more it is the next seat still in the game (see [CR 800.4a]: "priority passes
    /// to the next player in turn order who's still in the game"). It is defined for a player who
    /// has left too, as who comes after their seat: who takes the turn they would have begun
    /// (see [CR 800.4k]: "If a player who has left the game would begin a turn, that turn
    /// doesn’t begin.").
    ///
    /// # Panics
    ///
    /// If nobody is left in the game.
    ///
    /// [CR 103.1]: https://yawgatog.com/resources/magic-rules/#R1031
    /// [CR 117.3d]: https://yawgatog.com/resources/magic-rules/#R1173d
    /// [CR 800.4a]: https://yawgatog.com/resources/magic-rules/#R8004a
    /// [CR 800.4k]: https://yawgatog.com/resources/magic-rules/#R8004k
    #[inline]
    pub fn next_player(&self, player: Seat) -> Seat {
        debug_assert!(self.seated().contains(player));
        self.seating
            .next(player)
            .expect("a player still in the game")
    }

    /// The next player still in the game from `player`'s seat, to the left or to the right, or `None`
    /// where no other player is left. The left is clockwise, where the next player of the default
    /// turn order sits (see CR 103.1). It is about the seats alone, so it stays the same when an
    /// effect reverses the turn order ([`State::reverse_turn_order`]).
    #[cold]
    #[inline(never)]
    pub fn seated_beside(&self, player: Seat, left: bool) -> Option<Seat> {
        let others = self.players().without(player);
        if left {
            others.after(player)
        } else {
            others.before(player)
        }
    }

    /// Everyone dealt into the game, those who have left included, clockwise around the table from
    /// `first`. Where a player sits never changes, whichever way the turn order runs, so this is
    /// the order in which a client lays the players out.
    pub fn seated_clockwise_from(
        &self,
        first: Seat,
    ) -> impl Iterator<Item = Seat> + Clone + use<L> {
        self.seated().clockwise_from(first)
    }

    /// Reverses the turn order (see [CR 103.1]): "The game's default turn order begins with the
    /// starting player and proceeds clockwise." From now on it proceeds the other way around the
    /// table, and a second reversal restores it. The seats stay, and so do the extra turns that
    /// wait, which are taken before the order goes on from the last turn that was not extra. A
    /// game that began with two seats has one order either way, and keeps nothing.
    ///
    /// [CR 103.1]: https://yawgatog.com/resources/magic-rules/#R1031
    #[cold]
    pub fn reverse_turn_order(&mut self) {
        self.seating.reverse();
    }

    /// Whether the turn order is reversed ([`State::reverse_turn_order`]). Always false in a game
    /// of two seats.
    #[inline]
    pub fn turn_order_is_reversed(&self) -> bool {
        self.seating.reversed()
    }

    /// `players` in the order they act when several do (see [CR 101.4]): "If multiple players would
    /// make choices and/or take actions at the same time, the active player ... makes any choices
    /// required, then the next player in turn order ... makes any choices required, followed by the
    /// remaining nonactive players in turn order."
    ///
    /// [CR 101.4]: https://yawgatog.com/resources/magic-rules/#R1014
    #[inline]
    pub fn players_in_turn_order(
        &self,
        players: PlayerSet,
    ) -> impl Iterator<Item = Seat> + Clone + use<L> {
        self.players_in_turn_order_from(self.turn.active, players)
    }

    /// `players` in turn order from `first`: the order of what the rules have each player do in
    /// turn from a named one, as the start of the game does from the starting player (see [CR 103.5]):
    /// "First, the starting player declares whether they will take a mulligan. Then each other
    /// player in turn order does the same."
    ///
    /// [CR 103.5]: https://yawgatog.com/resources/magic-rules/#R1035
    #[inline]
    pub fn players_in_turn_order_from(
        &self,
        first: Seat,
        players: PlayerSet,
    ) -> impl Iterator<Item = Seat> + Clone + use<L> {
        debug_assert!(self.seated().contains(first));
        self.seating.in_turn_order(players, first)
    }

    /// The defending players of this turn's combat (see [CR 506.2]): "During the combat phase of a
    /// two-player game, the nonactive player is the defending player; that player, planeswalkers
    /// they control, and battles they protect may be attacked."
    ///
    /// With more players it is the same set (see [CR 802.2]): "all the attacking player's opponents are
    /// defending players during the combat phase."
    ///
    /// A Commander game uses this option by default (see [CR 903.2], implemented by `Format::commander()`): "The default multiplayer
    /// setup is the Free-for-All variant with the attack multiple players option and without the
    /// limited range of influence option." Free-for-All requires one attack option (see
    /// [CR 806.2b]): "Exactly one of the attack left, attack right, and attack multiple players
    /// options must be used."
    ///
    /// [CR 506.2]: https://yawgatog.com/resources/magic-rules/#R5062
    /// [CR 903.2]: https://yawgatog.com/resources/magic-rules/#R9032
    /// [CR 806.2b]: https://yawgatog.com/resources/magic-rules/#R8062b
    /// [CR 802.2]: https://yawgatog.com/resources/magic-rules/#R8022
    #[inline]
    pub fn defending_players(&self) -> PlayerSet {
        self.opponents_of(self.turn.active)
    }

    /// The defending player an attacking creature attacks now: the player, the controller of the
    /// planeswalker, or the protector of the battle (see [CR 508.5]): "the defending player it's referring to is the player that
    /// creature is attacking, the controller of the planeswalker that creature is attacking, or the
    /// protector of the battle that creature is attacking." Nobody for a creature that is not
    /// attacking, and for one whose planeswalker was removed from combat (see [CR 506.4c]): "It
    /// continues to be an attacking creature, although it is not attacking any player,
    /// planeswalker, or battle."
    ///
    /// [CR 508.5]: https://yawgatog.com/resources/magic-rules/#R5085
    /// [CR 506.4c]: https://yawgatog.com/resources/magic-rules/#R5064c
    #[inline]
    pub fn defending_player(&self, attacker: L::Slot) -> Option<Seat> {
        match self.object(attacker).attack_target()? {
            AttackTarget::Player(player) => Some(player),
            AttackTarget::Planeswalker(walker) => Some(self.controller(walker)),
            AttackTarget::Battle(battle) => self.protector(battle),
            AttackTarget::Removed | AttackTarget::RemovedPlaneswalker(_) => None,
        }
    }

    /// The players who know the identity of the object in `slot` ([`State::knows`]).
    #[inline]
    pub fn who_knows(&self, slot: L::Slot) -> PlayerSet {
        self.players().filter(|player| self.knows(player, slot))
    }

    /// Every object in `zone`, whoever owns it: both libraries, say, or every card in exile
    /// (see [CR 400.1]): "Each player has their own library, hand, and graveyard. The other zones are
    /// shared by all players."
    ///
    /// Components of a merged permanent have no zone of their own ([`Zone::Merged`]).
    ///
    /// [CR 400.1]: https://yawgatog.com/resources/magic-rules/#R4001
    #[inline]
    pub fn in_zone(&self, zone: Zone) -> Bitboard<L::Slot> {
        match zone {
            Zone::Stack => self.zone(ZoneKey::Stack),
            Zone::Nowhere | Zone::Merged | Zone::Outside => Bitboard::EMPTY,
            Zone::Command => self.command_zone(),
            Zone::Ante => self.ante_zone(),
            Zone::Library | Zone::Hand | Zone::Battlefield | Zone::Graveyard | Zone::Exile => self
                .zones
                .members
                .iter()
                .fold(Bitboard::EMPTY, |all, owned| all | owned[zone.index()]),
        }
    }
}

/// The entries of the per-player `table` for the `seated` players, who sit in the first seats:
/// what a write to every player's entry changes, so that a seat nobody sits in keeps its
/// starting value.
#[inline]
pub(crate) fn seated_entries<T: Item>(seated: PlayerSet, table: &mut impl Table<T>) -> &mut [T] {
    let seats = seated.count() as usize;
    debug_assert_eq!(
        seated,
        PlayerSet::seats(seats),
        "the first seats are seated"
    );
    &mut table.as_mut_slice()[..seats]
}

#[cfg(test)]
mod tests {
    use crate::ids::Seat;
    use crate::layout::Small;
    use crate::profile::Profile;
    use crate::state::State;

    #[test]
    fn merged_components_have_no_zone_membership() {
        let state = State::<Small>::empty(Profile::EXACT);
        assert!(state.in_zone(vellum_card::Zone::Merged).is_empty());
    }

    #[test]
    fn the_rules_name_players_by_sets_and_orders() {
        let mut s = State::<Small>::empty(Profile::EXACT);
        s.board().set_active(Seat::P1);
        let everyone = s.players();
        assert_eq!(everyone.count(), 2);
        assert!(everyone.contains(Seat::P0) && everyone.contains(Seat::P1));
        assert_eq!(s.opponents_of(Seat::P0).sole(), Some(Seat::P1));
        assert_eq!(s.defending_players(), s.opponents_of(Seat::P1));
        assert_eq!(s.next_player(Seat::P1), Seat::P0);

        let order = |players: &mut dyn Iterator<Item = Seat>| players.collect::<Vec<_>>();
        // The active player first (CR 101.4), or a named one; a decision lists them by seat.
        assert_eq!(
            order(&mut s.players_in_turn_order(everyone)),
            [Seat::P1, Seat::P0]
        );
        assert_eq!(
            order(&mut s.players_in_turn_order_from(Seat::P0, everyone)),
            [Seat::P0, Seat::P1]
        );
        assert_eq!(order(&mut everyone.in_seat_order()), [Seat::P0, Seat::P1]);
        assert_eq!(
            order(&mut s.players_in_turn_order(s.opponents_of(Seat::P1))),
            [Seat::P0]
        );
    }
}
