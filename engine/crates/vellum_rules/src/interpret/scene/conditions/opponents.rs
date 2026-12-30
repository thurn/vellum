//! Conditions about the ability's controller and the other players of the game: who attacked them
//! during that player's own last turn or this combat, and whether one of their opponents has more
//! life than another.
//!
//! Implements: none. Reads what the declaration of attackers noted, and life totals.

use vellum_card::Condition;

use super::Scene;
use crate::layout::Layout;
use crate::state::Count;

impl<L: Layout> Scene<'_, L> {
    /// Whether `condition` holds: [`Condition::AttackedYouLastTurn`],
    /// [`Condition::AttackedYouThisCombat`] or [`Condition::HigherLifeThanAnotherOpponent`], or
    /// [`Condition::AttackedPlayerThisTurnWith`] of any players. No other one does.
    #[cold]
    #[inline(never)]
    pub(super) fn of_opponents(&self, condition: Condition) -> bool {
        // See CR 508.6. Noted as attackers were declared (`State::note_attacked_with`).
        if let Condition::AttackedPlayerThisTurnWith {
            attacker,
            filter,
            defender,
        } = condition
        {
            let defenders = self.players(defender);
            return self.players(attacker).any(|player| {
                defenders.any(|other| self.s.attacked_player_with(self.t, player, filter, other))
            });
        }
        let you = self.you();
        if let Condition::HigherLifeThanAnotherOpponent(players) = condition {
            let opponents = self.s.opponents_of(you);
            let life = |player| self.s.player(player).life();
            return (self.players(players))
                .any(|ahead| opponents.any(|other| life(other) < life(ahead)));
        }
        let (attackers, count) = if let Condition::AttackedYouLastTurn(players) = condition {
            (players, Count::AttackedPlayersOwnTurn)
        } else if let Condition::AttackedYouThisCombat(players) = condition {
            (players, Count::AttackedPlayersThisCombat)
        } else {
            return false;
        };
        // A player who attacked and has left the game since attacked all the same (see CR 800.4i).
        (self.s)
            .with_departed_actors(attackers, self.players(attackers))
            .any(|player| self.s.attacked_player_in(self.t, count, player, you))
    }
}
