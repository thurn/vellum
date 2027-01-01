//! Who controls what a noun names, and whose zone it is in. Also the nouns made of a filter without
//! its controller, or without a card type.

use super::super::Ctx;
use super::super::words::with_article;
use super::{Kind, Noun};
use crate::Types;
use crate::effect::Players;
use crate::filter::Filter;
use crate::phrases::OPPONENT_WHOSE_TURN_IT_IS;

/// "A permanent an opponent owns", but "permanents your opponents own".
pub(super) fn opponents_own(noun: &mut Noun) {
    noun.numbered_suffix(
        "an opponent owns".to_owned(),
        "your opponents own".to_owned(),
    );
}

impl Ctx {
    /// Adds what `players` did this turn to `noun`, if they are named by that, as "target player
    /// who lost life this turn" is. False for players named another way.
    pub(super) fn add_this_turn(&mut self, noun: &mut Noun, players: Players, kind: Kind) -> bool {
        match players {
            Players::DealtCombatDamageByThisThisTurn => {
                let who = if kind == Kind::Player {
                    "who"
                } else {
                    "whose controller"
                };
                let this = self.this_word();
                noun.suffix(format!("{who} was dealt combat damage by {this} this turn"));
            }
            Players::DealtDamageByThis if kind == Kind::Player => {
                noun.kinds = vec!["opponent".to_owned()];
                noun.suffix("previously dealt damage by it".to_owned());
            }
            // "Target creature that player controls", after "during an opponent's turn".
            players if kind == Kind::Permanent && players == OPPONENT_WHOSE_TURN_IT_IS => {
                noun.suffix("that player controls".to_owned());
            }
            Players::LostLifeThisTurn => noun.suffix("who lost life this turn".to_owned()),
            Players::AttackedThisTurn => noun.suffix("who attacked this turn".to_owned()),
            _ => return false,
        }
        true
    }

    /// The creatures matching a filter, including when it names no card type.
    pub(in crate::render) fn creatures_matching(&mut self, filter: Filter) -> String {
        let kind = Kind::Permanent;
        let mut noun = self.noun(Filter::Types(Types::CREATURE), kind);
        self.add(&mut noun, filter, kind);
        noun.plural(kind)
    }

    /// The noun of a filter with its `Filter::Whose(Players::You)` stripped, when it has one
    /// (including `Filter::All` with three or more parts, such as "a creature with power 4 or
    /// greater").
    pub(in crate::render) fn noun_without_you(
        &mut self,
        filter: Filter,
        kind: Kind,
    ) -> Option<Noun> {
        self.noun_without_whose(filter, kind, Players::You)
    }

    /// [`Ctx::noun_without_you`] for any `whose`, such as "your team".
    pub(in crate::render) fn noun_without_whose(
        &mut self,
        filter: Filter,
        kind: Kind,
        whose: Players,
    ) -> Option<Noun> {
        let named = |part: &Filter| matches!(part, Filter::Whose(players) if **players == whose);
        if named(&filter) {
            return Some(self.noun(Filter::Any, kind));
        }
        let Filter::All(parts) = filter else {
            return None;
        };
        if !parts.iter().any(named) {
            return None;
        }
        let mut noun = Noun::default();
        for &part in parts {
            if !named(&part) {
                self.add(&mut noun, part, kind);
            }
        }
        Some(noun)
    }

    /// "You control", "an opponent controls", and with `does` false, "you don't control".
    pub(in crate::render) fn controls(&mut self, players: Players, does: bool) -> String {
        let (who, third) = match players {
            Players::You => ("you".to_owned(), false),
            Players::EachOpponent => ("an opponent".to_owned(), true),
            Players::EachPlayer => ("a player".to_owned(), true),
            Players::DefendingPlayer if self.defender_named => ("that player".to_owned(), true),
            Players::NextSeated(&of, left) => (self.seat_beside(of, left), true),
            other @ (Players::Target(_)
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
            | Players::EachTeammate
            | Players::Who(..)
            | Players::ThatPlayer
            | Players::SubgameNonwinners
            | Players::ClashOpponent
            | Players::RightOfController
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
            | Players::DamagedOpponents
            | Players::VotingWithYou(_)
            | Players::YouAnd(_)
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
            | Players::EachOther(_)) => (self.player(other), true),
        };
        match (does, third) {
            (true, false) => format!("{who} control"),
            (true, true) => format!("{who} controls"),
            (false, false) => format!("{who} don't control"),
            (false, true) => format!("{who} doesn't control"),
        }
    }

    /// Whose zone it is, as the owner of the cards in it: "your", "an opponent's".
    pub(in crate::render) fn zone_owner(&mut self, players: Players) -> String {
        match players {
            Players::EachOpponent => "an opponent's".to_owned(),
            Players::EachPlayer => "a".to_owned(),
            other @ (Players::You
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
            | Players::EachTeammate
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
            | Players::DamagedOpponents
            | Players::VotingWithYou(_)
            | Players::YouAnd(_)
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
            | Players::EachOther(_)) => self.possessive(other),
        }
    }

    /// "Ability you control from an enchantment source": an ability has no card types of its
    /// own, so what `filter` names, its types or that it is colorless, is its source's.
    pub(super) fn of_source(&mut self, noun: &mut Noun, filter: Filter) {
        let mut source = self.noun(filter, Kind::Source).singular(Kind::Source);
        // "From an artifact, creature, enchantment, or land": a list of every kind of permanent
        // an ability is on says the kinds alone.
        let every_kind = crate::Types::ARTIFACT
            .union(crate::Types::CREATURE)
            .union(crate::Types::ENCHANTMENT)
            .union(crate::Types::LAND);
        if filter == Filter::Types(every_kind) {
            source = source.replacen(" source", "", 1);
        }
        noun.suffix(format!("from {}", with_article(&source)));
    }
}
