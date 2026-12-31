//! Wording of one of two amounts.

use super::super::Ctx;
use crate::effect::{Amount, PaidAmount};
use crate::mana::Term;

impl Ctx {
    /// One of two amounts ([`Amount::If`]) where no sentence says "instead" around it.
    pub(in crate::render) fn amount_if(&mut self, amount: Amount) -> String {
        let Amount::If {
            condition,
            then,
            otherwise,
        } = amount
        else {
            return self.amount(amount);
        };
        // The greater of an amount and a number: "2 or the greatest power among Dinosaurs you
        // control, whichever is greater".
        if let crate::Condition::Compare(left, crate::Comparison::AtLeast, right) = *condition
            && (left, right) == (*then, *otherwise)
            && matches!(right, Amount::Fixed(_))
        {
            let (then, otherwise) = (self.amount(*then), self.amount(*otherwise));
            return format!("{otherwise} or {then}, whichever is greater");
        }
        let (then, otherwise) = (self.amount(*then), self.amount(*otherwise));
        let condition = self.condition(*condition);
        format!("{then} if {condition}, or {otherwise} otherwise")
    }
}

/// The one condition of a product whose terms' amounts are each fixed or one of two fixed
/// amounts under it ([`Amount::If`]); `None` for any other product.
pub(super) fn instead_condition(terms: &[Term]) -> Option<crate::Condition> {
    let mut found = None;
    for term in terms {
        match term.amount {
            Amount::If {
                condition,
                then: Amount::Fixed(_),
                otherwise: Amount::Fixed(_),
            } => match found {
                None => found = Some(*condition),
                Some(seen) if seen == *condition => {}
                Some(_) => return None,
            },
            Amount::Fixed(_) => {}
            Amount::X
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
            | Amount::Plus(..)
            | Amount::Difference(..)
            | Amount::AbsoluteDifference(..)
            | Amount::Sum(..)
            | Amount::Quotient(..)
            | Amount::DividedBy { .. }
            | Amount::Half { .. }
            | Amount::Fraction { .. }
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
            | Amount::Life(_)
            | Amount::Most(..)
            | Amount::Fewest(..)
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
            | Amount::BushidoPoints(_)
            | Amount::PlayerCounters(..)
            | Amount::PlayersWithMore(..)
            | Amount::PlayersWithAtLeastMore(..)
            | Amount::PlayersWho(..)
            | Amount::Devotion { .. }
            | Amount::ManaSymbols { .. }
            | Amount::If { .. } => return None,
        }
    }
    found
}
