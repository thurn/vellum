//! Wording for the players that a condition is true of ([`Amount::PlayersWho`](crate::Amount::PlayersWho)).

use crate::effect::{Amount, Comparison, Condition, Objects, Players, Span, Tally};
use crate::{Filter, Zone};

use super::Ctx;
use crate::phrases::{
    A_POISONED_PLAYER_IS_ATTACKED, AN_OPPONENT_IS_BELOW_HALF_LIFE, IS_AT_MOST_HALF_LIFE,
    IS_BEING_ATTACKED, IS_BELOW_HALF_LIFE, THAT_PLAYER_HAS_AN_UNATTACKED_OPPONENT,
};
use crate::render::filters::Kind;
use crate::render::words::number;

/// What is said of the life total of a player it is less than half of the starting one of.
const BELOW_HALF: &str = "life total is less than half their starting life total";

/// What follows "opponent" and "opponents" for a condition that has its own phrase: "being
/// attacked", or "who has three or more poison counters" and "who have" them.
fn set_phrase(condition: Condition) -> Option<(String, String)> {
    if condition == IS_BEING_ATTACKED {
        return Some(("being attacked".to_owned(), "being attacked".to_owned()));
    }
    if condition == IS_BELOW_HALF_LIFE {
        let whose = format!("whose {BELOW_HALF}");
        return Some((whose.clone(), whose));
    }
    let Condition::Compare(left, comparison, Amount::Fixed(n)) = condition else {
        return None;
    };
    match (left, comparison, n) {
        (
            Amount::Tally(Players::You, Tally::CardsDrawn, Span::ThisTurn),
            Comparison::AtLeast,
            2..,
        ) => {
            let drew = format!("who drew {} or more cards this turn", number(n));
            Some((drew.clone(), drew))
        }
        (
            Amount::Tally(Players::You, Tally::LandsEntered, Span::ThisTurn),
            Comparison::AtLeast,
            2..,
        ) => {
            let had = format!(
                "who had {} or more lands enter the battlefield under their control this turn",
                number(n)
            );
            Some((had.clone(), had))
        }
        (
            Amount::Tally(Players::You, Tally::CombatVictimsByName(name), Span::ThisGame),
            Comparison::AtLeast,
            1,
        ) => {
            let dealt = format!("dealt combat damage this game by a creature named {name}");
            Some((dealt.clone(), dealt))
        }
        // A speed is at most 4, so one below it is not max speed (see CR 702.179e: "A player has
        // max speed if their speed is 4").
        (Amount::Speed(Players::You), Comparison::LessThan, 4) => Some((
            "who doesn't have max speed".to_owned(),
            "who don't have max speed".to_owned(),
        )),
        (Amount::PlayerCounters(Players::You, kind), Comparison::AtLeast, 2..) => {
            let held = format!("{} or more {} counters", number(n), kind.name());
            Some((format!("who has {held}"), format!("who have {held}")))
        }
        _ => None,
    }
}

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

    /// "That player has another opponent who isn't being attacked", "one or more players
    /// being attacked are poisoned" and "an opponent's life total is
    /// less than half their starting life total".
    pub(in crate::render) fn some_player_said(condition: Condition) -> Option<String> {
        if condition == THAT_PLAYER_HAS_AN_UNATTACKED_OPPONENT {
            return Some("that player has another opponent who isn't being attacked".to_owned());
        }
        if condition == A_POISONED_PLAYER_IS_ATTACKED {
            return Some("one or more players being attacked are poisoned".to_owned());
        }
        if condition == IS_AT_MOST_HALF_LIFE {
            return Some(
                "your life total is less than or equal to half your starting life total".to_owned(),
            );
        }
        if condition == AN_OPPONENT_IS_BELOW_HALF_LIFE {
            return Some(format!("an opponent's {BELOW_HALF}"));
        }
        None
    }

    /// The players an [`Amount::PlayersWho`](crate::Amount::PlayersWho) counts, one and many: "opponent who lost life
    /// this turn", "opponents who lost life this turn". The condition is read of each of them
    /// in the place of "you", so its "you" is left out.
    pub(in crate::render) fn players_with_more(
        &mut self,
        players: Players,
        by: u8,
        amount: Amount,
    ) -> (String, String) {
        let (one, many) = self.players_who(players, Condition::All(&[]));
        // "At least two more lands than you."
        let margin = if by > 1 {
            format!("at least {} ", crate::render::words::number(by))
        } else {
            String::new()
        };
        // "Opponents who control more creatures than you."
        if let Some(("control", noun)) = self.holding(amount) {
            return (
                format!("{one} who controls {margin}more {noun} than you"),
                format!("{many} who control {margin}more {noun} than you"),
            );
        }
        let more = match amount {
            Amount::Count(Objects::InZoneOf {
                zone: Zone::Hand,
                players: Players::You,
                filter: Filter::Any,
            }) => format!("{margin}more cards in their hand than you"),
            Amount::Life(Players::You) => format!("{margin}more life than you"),
            other if by > 1 => {
                format!("a {} at least {by} greater than yours", self.amount(other))
            }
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

    #[allow(clippy::too_many_lines, reason = "one arm per group of players")]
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
            Players::DamagedOpponents => (
                "opponent dealt damage".to_owned(),
                "opponents dealt damage".to_owned(),
            ),
            Players::VotingWithYou(with) => {
                let which = if with { "voted" } else { "didn't vote" };
                (
                    format!("opponent who voted for a choice you {which} for"),
                    format!("opponents who voted for a choice you {which} for"),
                )
            }
            other @ (Players::You
            | Players::YouAnd(_)
            | Players::Target(_)
            | Players::YouAndTarget(_)
            | Players::ControllerOf(_)
            | Players::OpponentsOfController(_)
            | Players::OwnerOf(_)
            | Players::Enchanted
            | Players::DefendingPlayer
            | Players::ModeChooser
            | Players::GiftRecipient
            | Players::Chosen
            | Players::MostLife
            | Players::NotedInDraft(_)
            | Players::LeastLife
            | Players::Who(..)
            | Players::ThatPlayer
            | Players::SubgameNonwinners
            | Players::ClashOpponent
            | Players::RightOfController
            | Players::NextSeated(..)
            | Players::OneOfChosen
            | Players::OtherChosen
            | Players::WhoChose(_)
            | Players::ChosenForCost
            | Players::YouAndChosen
            | Players::YouAndThatPlayer
            | Players::YouAndDefendingPlayer
            | Players::YouAndAttacked
            | Players::Unable
            | Players::OpponentsUnable
            | Players::SacrificedThisWay
            | Players::AttackedThisTurn
            | Players::ControllerWhenBlockedBy { .. }
            | Players::LostLifeThisTurn
            | Players::TargetOrController(_)
            | Players::DamagedThisWay
            | Players::Unpaid
            | Players::HighestRollers
            | Players::WithNumber(_)
            | Players::DidntDiscard(_)
            | Players::DidntDiscardCount { .. }
            | Players::DealtCombatDamageByThisThisTurn
            | Players::AttackedByThisTurn(_)
            | Players::OpponentsWhoAttackedYou
            | Players::OpponentsWho(_)
            | Players::OpponentsControllingMore(_)
            | Players::ControllingMostPermanents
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
        // "Each player who sacrificed a Plains this way".
        if let Condition::Compare(
            Amount::SacrificedMatching(&Filter::All([what @ .., Filter::Whose(Players::You)])),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ) = condition
            && let [what] = what
        {
            let kind = Kind::Permanent;
            let what = self.noun(*what, kind).indefinite(kind);
            let who = format!("who sacrificed {what} this way");
            return (format!("{one} {who}"), format!("{many} {who}"));
        }
        if let Some((has, have)) = set_phrase(condition) {
            return (format!("{one} {has}"), format!("{many} {have}"));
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
