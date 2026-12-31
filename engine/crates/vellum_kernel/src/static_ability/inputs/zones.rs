//! Hand and graveyard amount classification for [`super::Inputs`].
//!
//! Implements: none. Classifies which non-battlefield changes mark the layer results stale.

use vellum_card::{Amount, PaidAmount};

use super::super::{
    GraveyardScope, HandScope, graveyard_cards, graveyards_with, most_in_an_opponents_hand,
    other_graveyard_cards,
};

/// Whether the layers' reading of `amount` counts the cards in a hand.
#[allow(
    clippy::match_wildcard_for_single_variants,
    reason = "the guards pick amounts by shape"
)]
pub(super) fn reads_hand(amount: &Amount) -> bool {
    match amount {
        Amount::Count(objects) if HandScope::of(objects).is_some() => true,
        amount if most_in_an_opponents_hand(amount) => true,
        Amount::Times(_, amount)
        | Amount::Plus(_, amount)
        | Amount::AtMost(_, amount)
        | Amount::DividedBy { of: amount, .. }
        | Amount::Half { of: amount, .. }
        | Amount::Fraction { of: amount, .. } => reads_hand(amount),
        Amount::Sum(a, b) => reads_hand(a) || reads_hand(b),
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
        | Amount::Power(_)
        | Amount::Toughness(_)
        | Amount::Devoured(_)
        | Amount::DevouredMatching(..)
        | Amount::TimesMutated(_)
        | Amount::CastsOfCommander(_)
        | Amount::Divided { .. }
        | Amount::DividedEvenly { .. }
        | Amount::Quotient(..)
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
        | Amount::Difference(..)
        | Amount::AbsoluteDifference(..)
        | Amount::DieResult
        | Amount::WereAttached(_)
        | Amount::AttachedToRecipient(_)
        | Amount::WerePermanents(_)
        | Amount::BushidoPoints(_)
        | Amount::Greatest(..)
        | Amount::Least(..)
        | Amount::Distinct(..)
        | Amount::Party(_) => false,
    }
}

/// Whether the layers' reading of `amount` counts cards in graveyards.
pub(super) fn reads_graveyards(amount: &Amount) -> bool {
    match amount {
        Amount::Count(objects) | Amount::Greatest(vellum_card::Stat::ManaValue, objects) => {
            if let vellum_card::Objects::And(a, b) = objects {
                graveyard_cards(a).is_some() || graveyard_cards(b).is_some()
            } else {
                graveyard_cards(objects).is_some() || other_graveyard_cards(objects).is_some()
            }
        }
        Amount::ManaSymbols { objects, .. } => graveyard_cards(objects).is_some(),
        Amount::Distinct(vellum_card::Quality::CardType, objects) => {
            GraveyardScope::of(objects).is_some()
        }
        Amount::Times(_, amount)
        | Amount::Plus(_, amount)
        | Amount::AtMost(_, amount)
        | Amount::DividedBy { of: amount, .. }
        | Amount::Half { of: amount, .. }
        | Amount::Fraction { of: amount, .. } => reads_graveyards(amount),
        Amount::Sum(a, b) => reads_graveyards(a) || reads_graveyards(b),
        Amount::PlayersWho(..) => graveyards_with(amount).is_some(),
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
        | Amount::Power(_)
        | Amount::Toughness(_)
        | Amount::Devoured(_)
        | Amount::DevouredMatching(..)
        | Amount::TimesMutated(_)
        | Amount::CastsOfCommander(_)
        | Amount::Divided { .. }
        | Amount::DividedEvenly { .. }
        | Amount::Quotient(..)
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
        | Amount::Devotion { .. }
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
        | Amount::Difference(..)
        | Amount::AbsoluteDifference(..)
        | Amount::DieResult
        | Amount::WereAttached(_)
        | Amount::AttachedToRecipient(_)
        | Amount::WerePermanents(_)
        | Amount::BushidoPoints(_)
        | Amount::Greatest(..)
        | Amount::Least(..)
        | Amount::Distinct(..)
        | Amount::Party(_) => false,
    }
}
