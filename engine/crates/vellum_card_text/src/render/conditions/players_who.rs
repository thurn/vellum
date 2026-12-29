//! Wording for the players that a condition is true of ([`Amount::PlayersWho`](crate::Amount::PlayersWho)).

use crate::effect::{Amount, Comparison, Condition, Objects, Players};
use crate::{Filter, Zone};

use super::Ctx;
use crate::render::filters::Kind;
use crate::render::words::number;

impl Ctx {
    /// Game Over's "a player's life total is less than or equal to half their starting life
    /// total": at least one player passes the test, each against their own starting total.
    pub(in crate::render) fn a_players_life(
        left: Amount,
        comparison: Comparison,
        right: Amount,
    ) -> Option<String> {
        let (
            Amount::PlayersWho(
                Players::EachPlayer,
                &Condition::Compare(
                    Amount::Life(Players::You),
                    Comparison::AtMost,
                    Amount::Half {
                        of: &Amount::StartingLife(Players::You),
                        round_up: false,
                    },
                ),
            ),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ) = (left, comparison, right)
        else {
            return None;
        };
        Some(
            "a player's life total is less than or equal to half their starting life total"
                .to_owned(),
        )
    }

    /// The players an [`Amount::PlayersWho`](crate::Amount::PlayersWho) counts, one and many: "opponent who lost life
    /// this turn", "opponents who lost life this turn". The condition is read of each of them
    /// in the place of "you", so its "you" is left out.
    pub(in crate::render) fn players_with_more(
        &mut self,
        players: Players,
        amount: Amount,
    ) -> (String, String) {
        let (one, many) = self.players_who(players, Condition::All(&[]));
        // "Opponents who control more creatures than you."
        if let Some(("control", noun)) = self.holding(amount) {
            return (
                format!("{one} who controls more {noun} than you"),
                format!("{many} who control more {noun} than you"),
            );
        }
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
            format!("{one} who has {more}"),
            format!("{many} who have {more}"),
        )
    }

    /// "Graveyard with seven or more cards in it": every player's graveyard that holds some number
    /// of cards, one and many.
    fn graveyards_with(
        &mut self,
        players: Players,
        condition: Condition,
    ) -> Option<(String, String)> {
        let Condition::Compare(
            Amount::Count(&Objects::InZoneOf {
                zone: Zone::Graveyard,
                players: Players::You,
                filter,
            }),
            Comparison::AtLeast,
            Amount::Fixed(size),
        ) = condition
        else {
            return None;
        };
        if players != Players::EachPlayer {
            return None;
        }
        let kind = Kind::Card(None);
        let cards = self.noun(filter, kind).plural(kind);
        let size = number(size);
        Some((
            format!("graveyard with {size} or more {cards} in it"),
            format!("graveyards with {size} or more {cards} in them"),
        ))
    }

    pub(in crate::render) fn players_who(
        &mut self,
        players: Players,
        condition: Condition,
    ) -> (String, String) {
        if let Some(graveyards) = self.graveyards_with(players, condition) {
            return graveyards;
        }
        let (one, many) = match players {
            Players::EachOpponent => ("opponent".to_owned(), "opponents".to_owned()),
            Players::EachOther(Players::You) => {
                ("other player".to_owned(), "other players".to_owned())
            }
            Players::EachPlayer => ("player".to_owned(), "players".to_owned()),
            other @ (Players::You
            | Players::Target(_)
            | Players::YouAndTarget(_)
            | Players::ControllerOf(_)
            | Players::OpponentsOfController(_)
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
            | Players::RightOfController
            | Players::OneOfChosen
            | Players::OtherChosen
            | Players::YouAndChosen
            | Players::Unable
            | Players::OpponentsUnable
            | Players::SacrificedThisWay
            | Players::LostLifeThisTurn
            | Players::TargetOrController(_)
            | Players::DamagedThisWay
            | Players::Unpaid
            | Players::WithNumber(_)
            | Players::DidntDiscard(_)
            | Players::DidntDiscardCount { .. }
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
        // A condition that always holds counts every player, so there is nothing to say of them.
        if condition == Condition::All(&[]) {
            return (one, many);
        }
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
        // "Opponent who was dealt combat damage", "opponents who were".
        if let Some(rest) = said.strip_prefix("you were ") {
            return (
                format!("{one} who was {rest}"),
                format!("{many} who were {rest}"),
            );
        }
        let who = match said.strip_prefix("you ") {
            Some(rest) => format!("who {rest}"),
            None => format!("for whom {said}"),
        };
        (format!("{one} {who}"), format!("{many} {who}"))
    }
}
