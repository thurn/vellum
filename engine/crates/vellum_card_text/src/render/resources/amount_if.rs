//! Wording of one of two amounts.

use super::super::Ctx;
use crate::effect::Amount;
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
#[allow(clippy::too_many_lines, reason = "one arm per amount")]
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
            | Amount::CountersPaid
            | Amount::TotalPowerPaid
            | Amount::KeptOnTop
            | Amount::ChosenBefore
            | Amount::NontokensExiledThisWay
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
            | Amount::Count(_)
            | Amount::Times(..)
            | Amount::Plus(..)
            | Amount::Difference(..)
            | Amount::AbsoluteDifference(..)
            | Amount::Sum(..)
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
            | Amount::CrewPaymentCount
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
            | Amount::ColorsOf(_)
            | Amount::ChosenColorsOf(_)
            | Amount::CreatureTypesOf(_)
            | Amount::NotedTypes(_)
            | Amount::TypeWordCount(_)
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
            | Amount::NotedLifeTotal(_)
            | Amount::LifePaidToActivate(_)
            | Amount::EntryLifePaid(_)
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
            | Amount::TimesReplicated
            | Amount::SacrificedForSpell
            | Amount::NotedOnSpell(_)
            | Amount::EmergeToughness
            | Amount::TwoToTheX
            | Amount::TimesPaid(_)
            | Amount::TimesKicked
            | Amount::TimesKickedOf(_)
            | Amount::DamageTakenThisTurn(_)
            | Amount::TimesRegeneratedThisTurn(_)
            | Amount::DamageTakenFromThisTurn { .. }
            | Amount::DamageBySourceThisTurn(_)
            | Amount::AttacksThisTurn(_)
            | Amount::GreatestExiledThisTurn(_)
            | Amount::DamageDealtByThisToPlayerThisTurn(_)
            | Amount::AsCast(_)
            | Amount::CrewersThisTurn
            | Amount::ColorsSpent
            | Amount::ColorsSpentOf(_)
            | Amount::ActivationColorsSpent
            | Amount::ActivationManaFrom(_)
            | Amount::ManaSpentFrom { .. }
            | Amount::ManaSpentFromType { .. }
            | Amount::SnowManaSpent
            | Amount::UpkeepManaSpent(_)
            | Amount::ManaSpentOnEntrants
            | Amount::WereAttached(_)
            | Amount::WerePermanents(_)
            | Amount::BushidoPoints(_)
            | Amount::ColorSpent(..)
            | Amount::ManaSpent(_)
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
