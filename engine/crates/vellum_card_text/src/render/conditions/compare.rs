//! The words of a condition that compares two amounts: "if you control more creatures than
//! each other player".

use super::super::Ctx;
use super::super::filters::Kind;
use crate::effect::{Amount, Comparison, Condition, Objects, PaidAmount, Players};

impl Ctx {
    /// "If five or more mana was spent to cast that spell": a check of the triggering spell's
    /// mana made as the ability resolves. An intervening "if" says "at least five mana was spent
    /// to cast it" instead. `None` for any other condition.
    pub(in crate::render) fn spent_or_more(&mut self, condition: Condition) -> Option<String> {
        let Condition::Compare(
            Amount::Paid(PaidAmount::ManaSpent(spell @ Objects::TriggeredOn)),
            Comparison::AtLeast,
            Amount::Fixed(n),
        ) = condition
        else {
            return None;
        };
        let many = super::super::words::number(n);
        let spell = self.naming(spell, "that spell".to_owned());
        Some(format!("{many} or more mana was spent to cast {spell}"))
    }

    /// One amount held against another, in the words a card uses for the common shapes.
    #[allow(
        clippy::too_many_lines,
        reason = "one template per shape of comparison"
    )]
    pub(super) fn compare(
        &mut self,
        left: Amount,
        comparison: Comparison,
        right: Amount,
    ) -> String {
        if let (Amount::TimesResolvedThisTurn, Comparison::Equal, Amount::Fixed(n)) =
            (left, comparison, right)
        {
            let nth = super::super::words::ordinal(n);
            return format!("this is the {nth} time this ability has resolved this turn");
        }
        if let (Amount::TimesRegeneratedThisTurn(&of), Comparison::AtLeast, Amount::Fixed(1)) =
            (left, comparison, right)
        {
            return format!("{} regenerated this turn", self.objects(of));
        }
        // "If its mana value was 1 or greater": what the creature that died was.
        if let (Amount::ManaValue(Objects::TriggeredOn), Comparison::AtLeast, Amount::Fixed(least)) =
            (left, comparison, right)
            && self.trigger.map(|trigger| trigger.event) == Some(crate::TriggerEvent::Dies)
        {
            return format!("its mana value was {least} or greater");
        }
        // "If that spell's mana value is 5 or greater", of the spell that was cast or copied.
        if let (Amount::ManaValue(Objects::TriggeredOn), Comparison::AtLeast, Amount::Fixed(least)) =
            (left, comparison, right)
            && self.trigger.map(|trigger| trigger.event) == Some(crate::TriggerEvent::CastsOrCopies)
        {
            return format!("that spell's mana value is {least} or greater");
        }
        if comparison == Comparison::Prime {
            return self.prime(left);
        }
        if let Some(said) = self.compare_this_way(left, comparison, right) {
            return said;
        }
        // "If mana from a Treasure was spent to cast it".
        if matches!(left, Amount::Paid(PaidAmount::ManaSpentFrom { .. }))
            && matches!(
                (comparison, right),
                (Comparison::MoreThan, Amount::Fixed(0)) | (Comparison::AtLeast, Amount::Fixed(1))
            )
        {
            let amount = self.amount(left);
            if let Some(mana) = amount.strip_prefix("the amount of ") {
                return mana.replacen(" spent to cast ", " was spent to cast ", 1);
            }
        }
        // "If none of them were cast or no mana was spent to cast them".
        if let (
            Amount::Paid(PaidAmount::ManaSpentOnEntrants),
            Comparison::Equal,
            Amount::Fixed(0),
        ) = (left, comparison, right)
        {
            return "none of them were cast or no mana was spent to cast them".to_owned();
        }
        // "If the amount of mana spent to cast that spell was less than its mana value".
        if let (
            Amount::Paid(PaidAmount::ManaSpent(spent)),
            Comparison::LessThan,
            Amount::ManaValue(value),
        ) = (left, comparison, right)
            && spent == value
        {
            let subject = if let Objects::Target(_) = spent {
                "that spell".to_owned()
            } else {
                self.condition_subject(spent)
            };
            return format!(
                "the amount of mana spent to cast {subject} was less than its mana value"
            );
        }
        // "That opponent's speed is greater than each other player's speed".
        if let (
            Amount::Speed(player),
            Comparison::MoreThan,
            Amount::Most(Players::EachOther(other), &Amount::Speed(Players::You)),
        ) = (left, comparison, right)
            && *other == player
        {
            let whose = self.speed_owner(player);
            return format!("{whose} speed is greater than each other player's speed");
        }
        // "That player controls more lands than each other player".
        if let (
            Amount::Count(Objects::InZoneOf {
                zone: crate::Zone::Battlefield,
                players,
                filter,
            }),
            Comparison::MoreThan,
            Amount::Most(
                Players::EachOther(other),
                &Amount::Count(Objects::InZoneOf {
                    zone: crate::Zone::Battlefield,
                    players: Players::You,
                    filter: theirs,
                }),
            ),
        ) = (left, comparison, right)
            && other == *players
            && filter == theirs
            && **players != Players::You
        {
            let who = self.player(**players);
            let noun = self.noun(*filter, Kind::Permanent).plural(Kind::Permanent);
            return format!("{who} controls more {noun} than each other player");
        }
        if let Some(phrase) = self.compared_in_their_words(left, comparison, right) {
            return phrase;
        }
        if let Some(phrase) = self.against_each_opponent(left, comparison, right) {
            return phrase;
        }
        // "An opponent controls more lands than you": the most any of them has against
        // yours.
        if let Amount::Most(players, inner) = left
            && *inner == right
            && let Some((verb, noun)) = self.holding(right)
        {
            let who = match players {
                Players::EachOpponent => "an opponent".to_owned(),
                Players::EachPlayer => "a player".to_owned(),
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
                | Players::EachOther(_)) => self.player(other),
            };
            let than = match comparison {
                Comparison::MoreThan | Comparison::AtLeast => "more",
                Comparison::LessThan | Comparison::AtMost => "fewer",
                Comparison::Equal => "as many",
                Comparison::Prime => unreachable!("worded above"),
            };
            let word = if comparison == Comparison::Equal {
                "as"
            } else {
                "than"
            };
            let verb = if verb == "have" { "has" } else { "controls" };
            return format!("{who} {verb} {than} {noun} {word} you");
        }
        if let Amount::Fixed(n) = right
            && let Some(phrase) = self.compare_fixed(left, comparison, n)
        {
            return phrase;
        }
        if let Some(phrase) = self.many_counters(left, comparison, right) {
            return phrase;
        }
        let left = self.amount(left);
        let right = self.amount(right);
        let relation = match comparison {
            Comparison::AtLeast => "at least",
            Comparison::AtMost => "at most",
            Comparison::Equal => "equal to",
            Comparison::MoreThan => "greater than",
            Comparison::LessThan => "less than",
            Comparison::Prime => unreachable!("worded above"),
        };
        format!("{left} is {relation} {right}")
    }
}
