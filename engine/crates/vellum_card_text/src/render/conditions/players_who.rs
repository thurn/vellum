//! Wording for the players that a condition is true of ([`Amount::PlayersWho`](crate::Amount::PlayersWho)).

use crate::effect::{Amount, Comparison, Condition, Objects, Players};
use crate::{Filter, Zone};

use super::Ctx;

impl Ctx {
    /// The players an [`Amount::PlayersWho`](crate::Amount::PlayersWho) counts, one and many: "opponent who lost life
    /// this turn", "opponents who lost life this turn". The condition is read of each of them
    /// in the place of "you", so its "you" is left out.
    pub(in crate::render) fn players_with_more(
        &mut self,
        players: Players,
        amount: Amount,
    ) -> (String, String) {
        let (one, many) = self.players_who(players, Condition::All(&[]));
        // `players_who` words a condition that always holds: keep only the noun.
        let noun = |said: String| {
            said.split_once(" who ")
                .or_else(|| said.split_once(" for whom "))
                .map_or(said.clone(), |(noun, _)| noun.to_owned())
        };
        let more = match amount {
            Amount::Count(Objects::InZoneOf {
                zone: Zone::Hand,
                players: Players::You,
                filter: Filter::Any,
            }) => "more cards in their hand than you".to_owned(),
            Amount::Life(Players::You) => "more life than you".to_owned(),
            other => format!("a greater {} than you", self.amount(other)),
        };
        (
            format!("{} who has {more}", noun(one)),
            format!("{} who have {more}", noun(many)),
        )
    }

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
            | Players::LeastLife
            | Players::Who(..)
            | Players::ThatPlayer
            | Players::SubgameNonwinners
            | Players::ClashOpponent
            | Players::Unable
            | Players::OpponentsUnable
            | Players::SacrificedThisWay
            | Players::LostLifeThisTurn
            | Players::TargetOrController(_)
            | Players::DamagedThisWay
            | Players::Unpaid
            | Players::DidntDiscard(_)
            | Players::DealtCombatDamageByThisThisTurn
            | Players::AttackedByThisTurn(_)
            | Players::OpponentsWhoAttackedYou
            | Players::OpponentsWho(_)
            | Players::OpponentsControllingMore(_)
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
