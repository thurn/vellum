//! Whether an amount reads what was paid.

use super::{Amount, DividedTotal, PaidAmount};

impl Amount {
    /// Whether it reads what a cost took ([`Objects::Paid`]).
    pub const fn names_paid(&self) -> bool {
        match self {
            Amount::Paid(PaidAmount::TotalPowerPaid) => true,
            Amount::Fixed(_)
            | Amount::X
            | Amount::ThatMany
            | Amount::Paid(
                PaidAmount::CountersPaid
                | PaidAmount::TimesReplicated
                | PaidAmount::SacrificedForSpell
                | PaidAmount::EmergeToughness
                | PaidAmount::TimesPaid(_)
                | PaidAmount::TimesKicked
                | PaidAmount::CrewersThisTurn
                | PaidAmount::ColorSpentOnX(_)
                | PaidAmount::ColorsSpent
                | PaidAmount::ActivationColorsSpent
                | PaidAmount::ActivationManaFrom(_)
                | PaidAmount::ManaSpentOnEntrants
                | PaidAmount::SnowManaSpent
                | PaidAmount::UpkeepManaSpent(_)
                | PaidAmount::CrewPaymentCount,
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
            | Amount::WereAttached(_)
            | Amount::WerePermanents(_)
            | Amount::DieResult
            | Amount::PlayersAttacked
            | Amount::AttachedToRecipient(_)
            | Amount::PlayersLost
            | Amount::RemovedFromDraft(_)
            | Amount::HighestNotedInDraft(_) => false,
            Amount::Divided { total, .. } | Amount::DividedEvenly { total, .. } => match total {
                DividedTotal::Fixed(_) | DividedTotal::X | DividedTotal::Carried => false,
                DividedTotal::Of(amount) | DividedTotal::UpTo(amount) => amount.names_paid(),
            },
            Amount::BushidoPoints(objects)
            | Amount::Count(objects)
            | Amount::GreatestSharingCreatureType(objects)
            | Amount::AbilitiesAmong(_, objects)
            | Amount::Greatest(_, objects)
            | Amount::Least(_, objects)
            | Amount::Distinct(_, objects)
            | Amount::AllCounters(objects)
            | Amount::MatchingManaValues(objects)
            | Amount::UnlockedDoors(objects)
            | Amount::DamageTakenThisTurn(objects)
            | Amount::TimesRegeneratedThisTurn(objects) => objects.names_paid(),
            Amount::DamageTakenFromThisTurn { victim, by } => {
                victim.names_paid() || by.names_paid()
            }
            Amount::DamageTakenThisTurnFrom(victim, _) => victim.names_paid(),
            Amount::Times(_, amount)
            | Amount::Plus(_, amount)
            | Amount::AtMost(_, amount)
            | Amount::DividedBy { of: amount, .. }
            | Amount::Half { of: amount, .. }
            | Amount::Fraction { of: amount, .. }
            | Amount::OfEach(amount)
            | Amount::AsCast(amount) => amount.names_paid(),
            Amount::Difference(from, less)
            | Amount::AbsoluteDifference(from, less)
            | Amount::Sum(from, less)
            | Amount::Quotient(from, less) => from.names_paid() || less.names_paid(),
            Amount::Life(players)
            | Amount::UnspentMana(players)
            | Amount::UnspentManaOf(players, _)
            | Amount::Devotion { players, .. }
            | Amount::PlayerCounters(players, _)
            | Amount::ThoseOf(players)
            | Amount::ShuffledFor(players)
            | Amount::DiscardedThisWayBy(players)
            | Amount::LifePaidThisWayBy(players)
            | Amount::ManaPaidThisWayBy(players)
            | Amount::Speed(players)
            | Amount::CompletedDungeonsDistinct(players)
            | Amount::AllPlayerCounters(players)
            | Amount::PlayerCount(players)
            | Amount::StartingLife(players)
            | Amount::LifeAsTurnBegan(players)
            | Amount::UntappedLandsAsTurnBegan(players)
            | Amount::LandsPlayedThisTurn(players)
            | Amount::CommanderCasts(players)
            | Amount::GreatestCommanderManaValue(players)
            | Amount::IdentityColors(players)
            | Amount::Tally(players, ..)
            | Amount::DamageDealtByThisToPlayerThisTurn(players)
            | Amount::Party(players) => players.names_paid(),
            Amount::Most(players, amount)
            | Amount::Fewest(players, amount)
            | Amount::PlayersWithMore(players, amount)
            | Amount::PlayersWithAtLeastMore(players, _, amount) => {
                players.names_paid() || amount.names_paid()
            }
            Amount::PlayersWho(players, condition) => {
                players.names_paid() || condition.names_paid()
            }
            Amount::If {
                condition,
                then,
                otherwise,
            } => condition.names_paid() || then.names_paid() || otherwise.names_paid(),
            Amount::Power(objects)
            | Amount::BasePower(objects)
            | Amount::Toughness(objects)
            | Amount::NotedLifeTotal(objects)
            | Amount::Paid(
                PaidAmount::EntryLifePaid(objects)
                | PaidAmount::LifePaidToActivate(objects)
                | PaidAmount::ManaSpent(objects)
                | PaidAmount::TimesKickedOf(objects)
                | PaidAmount::ColorsSpentOf(objects)
                | PaidAmount::ManaSpentFrom { objects, .. }
                | PaidAmount::ManaSpentFromType { objects, .. }
                | PaidAmount::ColorSpent(objects, _),
            )
            | Amount::ManaValue(objects)
            | Amount::Counters(objects, _)
            | Amount::Devoured(objects)
            | Amount::DevouredMatching(objects, _)
            | Amount::TimesMutated(objects)
            | Amount::CastsOfCommander(objects)
            | Amount::DamageBySourceThisTurn(objects)
            | Amount::ExcessDamage(objects)
            | Amount::TotalToxic(objects)
            | Amount::ColorsOf(objects)
            | Amount::ManaSymbols { objects, .. }
            | Amount::ChosenColorsOf(objects)
            | Amount::AttacksThisTurn(objects)
            | Amount::GreatestExiledThisTurn(objects)
            | Amount::LargestStoredResultGroup(objects)
            | Amount::NotedTypes(objects)
            | Amount::CreatureTypesOf(objects)
            | Amount::GenericInCost(objects)
            | Amount::TypeWordCount(objects) => objects.names_paid(),
            Amount::NameStickers { on, .. } => match on {
                Some(objects) => objects.names_paid(),
                None => false,
            },
            Amount::StickerTotal { on, .. } => on.names_paid(),
        }
    }
}
