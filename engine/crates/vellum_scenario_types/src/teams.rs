//! Games between teams.

use crate::{Action, Assertion, Player, Scenario, TeamRules};

impl Scenario {
    /// Puts the players on teams, keeping the format's other rules. A team that shares a life
    /// total starts at its first seat's `.life(..)`, and a teammate's `.life(..)` must agree.
    #[must_use]
    pub const fn teams(mut self, teams: TeamRules) -> Scenario {
        self.setup.teams = Some(teams);
        self
    }
}

/// The open decision is the end of the game, which `player`'s team has won.
pub const fn team_wins(player: Player) -> Action {
    Action::assert(Assertion::TeamWon { player: player.0 })
}
