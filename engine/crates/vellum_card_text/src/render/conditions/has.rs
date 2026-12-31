//! What a player has, said after the player: "control two lands", "have five cards in hand".

use super::super::Ctx;
use super::super::filters::{Kind, zone_name};
use super::super::words::number;
use super::without_you::without_you;
use crate::Filter;
use crate::effect::{Amount, Comparison, Objects, PaidAmount, Players};
use crate::ids::Zone;

impl Ctx {
    /// "An opponent has at least four more cards in hand than you": the most any opponent has
    /// against yours and a number more.
    pub(super) fn opponent_has_more(
        &mut self,
        left: Amount,
        comparison: Comparison,
        right: Amount,
    ) -> Option<String> {
        let (Amount::Most(Players::EachOpponent, theirs), Amount::Plus(more, yours)) =
            (left, right)
        else {
            return None;
        };
        if theirs != yours || comparison != Comparison::AtLeast {
            return None;
        }
        let (verb, noun) = self.holding(*yours)?;
        let verb = if verb == "have" { "has" } else { "controls" };
        let more = number(more);
        Some(format!(
            "an opponent {verb} at least {more} more {noun} than you"
        ))
    }

    /// "If you control fewer creatures than each opponent" and "you have more cards in hand
    /// than each opponent": yours against the fewest or the most any of them has.
    pub(super) fn against_each_opponent(
        &mut self,
        left: Amount,
        comparison: Comparison,
        right: Amount,
    ) -> Option<String> {
        let (inner, than) = match (comparison, right) {
            (Comparison::LessThan, Amount::Fewest(Players::EachOpponent, inner)) => {
                (inner, "fewer")
            }
            (Comparison::MoreThan, Amount::Most(Players::EachOpponent, inner)) => (inner, "more"),
            _ => return None,
        };
        if *inner != left {
            return None;
        }
        let (verb, noun) = self.holding(left)?;
        Some(format!("you {verb} {than} {noun} than each opponent"))
    }

    /// "Defending player controls more lands than you": the same permanents counted for each
    /// of the two players (see CR 508.5).
    pub(super) fn defender_controls_more(
        &mut self,
        left: Amount,
        comparison: Comparison,
        right: Amount,
    ) -> Option<String> {
        let (
            Comparison::MoreThan,
            Amount::Count(Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(theirs),
            }),
            Amount::Count(Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(yours),
            }),
        ) = (comparison, left, right)
        else {
            return None;
        };
        let defenders = Filter::Whose(&Players::DefendingPlayer);
        let same_but_whose = theirs.len() == yours.len()
            && theirs.contains(&defenders)
            && theirs.iter().zip(yours.iter()).all(|(theirs, yours)| {
                if *theirs == defenders {
                    *yours == Filter::Whose(&Players::You)
                } else {
                    theirs == yours
                }
            });
        if !same_but_whose {
            return None;
        }
        let (_, noun) = self.holding(right)?;
        Some(format!("defending player controls more {noun} than you"))
    }

    /// What a player has, as "[player] [controls] [lands]" says it, for an amount about
    /// you: the permanents you control, your life, the cards in your hand.
    pub(super) fn holding(&mut self, amount: Amount) -> Option<(&'static str, String)> {
        match amount {
            Amount::Count(Objects::All {
                zone: Zone::Battlefield,
                filter,
            }) => {
                let noun = self.noun_without_you(*filter, Kind::Permanent)?;
                // Each of several is measured against its own power.
                let several = noun.plural(Kind::Permanent).replace(
                    " with toughness greater than its power",
                    " that each have toughness greater than their power",
                );
                Some(("control", several))
            }
            Amount::Count(&Objects::Other(&Objects::All {
                zone: Zone::Battlefield,
                filter,
            })) => {
                let noun = self.noun_without_you(filter, Kind::Permanent)?;
                Some(("control", format!("other {}", noun.plural(Kind::Permanent))))
            }
            Amount::Count(Objects::InZoneOf {
                zone,
                players: Players::You,
                filter,
            }) => {
                let noun = self
                    .noun(*filter, Kind::Card(None))
                    .plural(Kind::Card(None));
                // "200 or more cards in your library".
                let whose = if *zone == Zone::Library { "your " } else { "" };
                Some(("have", format!("{noun} in {whose}{}", zone_name(*zone))))
            }
            Amount::Count(Objects::All {
                zone: Zone::Hand,
                filter,
            }) => {
                let rest = without_you(*filter)?;
                let noun = self.noun(rest, Kind::Card(None)).plural(Kind::Card(None));
                Some(("have", format!("{noun} in hand")))
            }
            Amount::Life(Players::You) => Some(("have", "life".to_owned())),
            Amount::Fixed(_)
            | Amount::X
            | Amount::ThatMany
            | Amount::Paid(
                PaidAmount::CountersPaid
                | PaidAmount::TotalPowerPaid
                | PaidAmount::CrewPaymentCount
                | PaidAmount::LifePaidToActivate(_)
                | PaidAmount::EntryLifePaid(_)
                | PaidAmount::TimesReplicated
                | PaidAmount::SacrificedForSpell
                | PaidAmount::EmergeToughness
                | PaidAmount::TimesPaid(_)
                | PaidAmount::TimesKicked
                | PaidAmount::TimesKickedOf(_)
                | PaidAmount::CrewersThisTurn
                | PaidAmount::ColorsSpent
                | PaidAmount::ColorsSpentOf(_)
                | PaidAmount::ActivationColorsSpent
                | PaidAmount::ActivationManaFrom(_)
                | PaidAmount::ManaSpentFrom { .. }
                | PaidAmount::ManaSpentFromType { .. }
                | PaidAmount::SnowManaSpent
                | PaidAmount::UpkeepManaSpent(_)
                | PaidAmount::ManaSpentOnEntrants
                | PaidAmount::ColorSpentOnX(_)
                | PaidAmount::ColorSpent(..)
                | PaidAmount::ManaSpent(_),
            )
            | Amount::KeptOnTop
            | Amount::DistinctDieResults
            | Amount::ChosenBefore
            | Amount::NontokensExiledThisWay
            | Amount::CountersPutThisWay
            | Amount::GreatestMovedManaValue
            | Amount::DestroyedMatching(_)
            | Amount::SacrificedMatching(_)
            | Amount::PowerExiledMatching(_)
            | Amount::Votes(_)
            | Amount::VotesReceived
            | Amount::DestroyedThisWay
            | Amount::ManaValueDestroyed
            | Amount::Carried
            | Amount::ThoseOf(_)
            | Amount::ShuffledFor(_)
            | Amount::DiscardedThisWayBy(_)
            | Amount::LifePaidThisWayBy(_)
            | Amount::ManaPaidThisWayBy(_)
            | Amount::Count(_)
            | Amount::Times(..)
            | Amount::DividedBy { .. }
            | Amount::Half { .. }
            | Amount::Fraction { .. }
            | Amount::Plus(..)
            | Amount::Difference(..)
            | Amount::AbsoluteDifference(..)
            | Amount::Sum(..)
            | Amount::Quotient(..)
            | Amount::Greatest(..)
            | Amount::Least(..)
            | Amount::Distinct(..)
            | Amount::Party(_)
            | Amount::Power(_)
            | Amount::Toughness(_)
            | Amount::Devoured(_)
            | Amount::DevouredMatching(..)
            | Amount::TimesMutated(_)
            | Amount::CastsOfCommander(_)
            | Amount::Divided { .. }
            | Amount::DividedEvenly { .. }
            | Amount::PlayersAttacked
            | Amount::UnspentMana(_)
            | Amount::UnspentManaOf(..)
            | Amount::ExcessDamage(_)
            | Amount::GreatestSharingCreatureType(_)
            | Amount::AbilitiesAmong(..)
            | Amount::UnlockedDoors(_)
            | Amount::MatchingManaValues(_)
            | Amount::AllPlayerCounters(_)
            | Amount::ManaValue(_)
            | Amount::TotalToxic(_)
            | Amount::StickerTotal { .. }
            | Amount::ColorsOf(_)
            | Amount::ChosenColorsOf(_)
            | Amount::CreatureTypesOf(_)
            | Amount::NotedTypes(_)
            | Amount::NameStickers { .. }
            | Amount::TypeWordCount(_)
            | Amount::GenericInCost(_)
            | Amount::AtMost(..)
            | Amount::Counters(..)
            | Amount::AllCounters(_)
            | Amount::BasePower(_)
            | Amount::OfEach(_)
            | Amount::PlayerCounters(..)
            | Amount::Life(_)
            | Amount::Most(..)
            | Amount::Fewest(..)
            | Amount::PlayersWithMore(..)
            | Amount::PlayersWithAtLeastMore(..)
            | Amount::PlayersWho(..)
            | Amount::Devotion { .. }
            | Amount::ManaSymbols { .. }
            | Amount::If { .. }
            | Amount::Speed(_)
            | Amount::CompletedDungeonsDistinct(_)
            | Amount::PlayerCount(_)
            | Amount::PlayersLost
            | Amount::RemovedFromDraft(_)
            | Amount::HighestNotedInDraft(_)
            | Amount::NotedLifeTotal(_)
            | Amount::StartingLife(_)
            | Amount::LifeAsTurnBegan(_)
            | Amount::UntappedLandsAsTurnBegan(_)
            | Amount::LandsPlayedThisTurn(_)
            | Amount::CommanderCasts(_)
            | Amount::GreatestCommanderManaValue(_)
            | Amount::IdentityColors(_)
            | Amount::Tally(..)
            | Amount::TimesResolvedThisTurn
            | Amount::SpellsCastBefore
            | Amount::YourInstantsAndSorceriesCastBefore
            | Amount::InstantsAndSorceriesCastBefore
            | Amount::GreatestDamageThisTurn
            | Amount::ModesChosen
            | Amount::TriggeringX
            | Amount::TriggeringTargets
            | Amount::PermanentAndSpellColorsThisTurn
            | Amount::ChosenNumber
            | Amount::NotedOnSpell(_)
            | Amount::TwoToTheX
            | Amount::DamageTakenThisTurn(_)
            | Amount::TimesRegeneratedThisTurn(_)
            | Amount::DamageTakenFromThisTurn { .. }
            | Amount::DamageTakenThisTurnFrom(..)
            | Amount::DamageBySourceThisTurn(_)
            | Amount::AttacksThisTurn(_)
            | Amount::GreatestExiledThisTurn(_)
            | Amount::LargestStoredResultGroup(_)
            | Amount::DamageDealtByThisToPlayerThisTurn(_)
            | Amount::AsCast(_)
            | Amount::DieResult
            | Amount::WereAttached(_)
            | Amount::AttachedToRecipient(_)
            | Amount::WerePermanents(_)
            | Amount::BushidoPoints(_) => None,
        }
    }
}
