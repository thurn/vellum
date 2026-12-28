//! Conditions about who attacked "you", and about the life of one opponent beside another's.

use crate::{Condition, Players};

use super::Ctx;

impl Ctx {
    /// "A player attacked you during their last turn" ([`Condition::AttackedYouLastTurn`]), "none of
    /// those creatures attacked you" of the attackers a trigger counted
    /// ([`Condition::AttackedYouThisCombat`]), and "that opponent has more life than another of your
    /// opponents" ([`Condition::HigherLifeThanAnotherOpponent`]).
    pub(super) fn of_opponents(&mut self, condition: Condition, holds: bool) -> String {
        match condition {
            Condition::AttackedYouLastTurn(players) => {
                let who = match (players, holds) {
                    (Players::EachPlayer, true) => "a player".to_owned(),
                    (Players::EachPlayer, false) => "no player".to_owned(),
                    (Players::EachOpponent, true) => "an opponent".to_owned(),
                    (Players::EachOpponent, false) => "no opponent".to_owned(),
                    (_, true) => self.player(players),
                    (_, false) => format!("none of {}", self.player(players)),
                };
                format!("{who} attacked you during their last turn")
            }
            Condition::AttackedYouThisCombat(_) if holds => {
                "any of those creatures attacked you".to_owned()
            }
            Condition::AttackedYouThisCombat(_) => {
                "none of those creatures attacked you".to_owned()
            }
            Condition::HigherLifeThanAnotherOpponent(players) => {
                let who = if players == Players::ThatPlayer {
                    "that opponent".to_owned()
                } else {
                    self.player(players)
                };
                let verb = if holds { "has" } else { "doesn't have" };
                format!("{who} {verb} more life than another of your opponents")
            }
            other => unreachable!("{other:?} is said elsewhere"),
        }
    }
}
