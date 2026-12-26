//! Wording for the players that a condition is true of ([`Amount::PlayersWho`](crate::Amount::PlayersWho)).

use crate::effect::{Amount, Comparison, Condition, Players};

use super::Ctx;

impl Ctx {
    /// The players an [`Amount::PlayersWho`](crate::Amount::PlayersWho) counts, one and many: "opponent who lost life
    /// this turn", "opponents who lost life this turn". The condition is read of each of them
    /// in the place of "you", so its "you" is left out.
    pub(in crate::render) fn players_who(
        &mut self,
        players: Players,
        condition: Condition,
    ) -> (String, String) {
        let (one, many) = match players {
            Players::EachOpponent => ("opponent".to_owned(), "opponents".to_owned()),
            Players::EachOther(Players::You) => {
                ("other player".to_owned(), "other players".to_owned())
            }
            Players::EachPlayer => ("player".to_owned(), "players".to_owned()),
            other @ (Players::You
            | Players::Target(_)
            | Players::ControllerOf(_)
            | Players::OwnerOf(_)
            | Players::Enchanted
            | Players::DefendingPlayer
            | Players::GiftRecipient
            | Players::Chosen
            | Players::MostLife
            | Players::ThatPlayer
            | Players::SubgameNonwinners
            | Players::Unable
            | Players::Unpaid
            | Players::DealtCombatDamageByThisThisTurn
            | Players::AttackedByThisTurn(_)
            | Players::OpponentsWhoAttackedYou
            | Players::EachOther(_)) => {
                let among = self.player(other);
                (
                    format!("player among {among}"),
                    format!("players among {among}"),
                )
            }
        };
        // A speed is at most 4, so one below it is not max speed (see CR 702.179e: "A player has
        // max speed if their speed is 4").
        if condition
            == Condition::Compare(
                Amount::Speed(Players::You),
                Comparison::LessThan,
                Amount::Fixed(4),
            )
        {
            return (
                format!("{one} who doesn't have max speed"),
                format!("{many} who don't have max speed"),
            );
        }
        let said = self.condition(condition);
        let who = match said.strip_prefix("you ") {
            Some(rest) => format!("who {rest}"),
            None => format!("for whom {said}"),
        };
        (format!("{one} {who}"), format!("{many} {who}"))
    }
}
