//! Whether an amount can be read only as a spell or ability resolves.

use super::{Amount, PaidAmount};

impl Amount {
    /// Whether this means something only a resolving spell or ability has
    /// ([`crate::Objects::needs_a_resolution`]): its X, or how much an instruction before did.
    pub const fn needs_a_resolution(&self) -> bool {
        match self {
            Amount::Fixed(_)
            | Amount::Paid(
                PaidAmount::TimesReplicated
                | PaidAmount::SacrificedForSpell
                | PaidAmount::EmergeToughness
                | PaidAmount::TimesPaid(_)
                | PaidAmount::TimesKicked
                | PaidAmount::CrewersThisTurn
                | PaidAmount::SnowManaSpent,
            )
            | Amount::NotedOnSpell(_)
            | Amount::PermanentAndSpellColorsThisTurn
            | Amount::PlayersLost
            | Amount::RemovedFromDraft(_)
            | Amount::HighestNotedInDraft(_) => false,
            Amount::X
            | Amount::TwoToTheX
            | Amount::ThatMany
            | Amount::Paid(
                PaidAmount::CountersPaid
                | PaidAmount::TotalPowerPaid
                | PaidAmount::ColorSpentOnX(_)
                | PaidAmount::ColorsSpent
                | PaidAmount::ActivationColorsSpent
                | PaidAmount::ActivationManaFrom(_)
                | PaidAmount::ManaSpentOnEntrants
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
            | Amount::ThoseOf(_)
            | Amount::ShuffledFor(_)
            | Amount::DiscardedThisWayBy(_)
            | Amount::LifePaidThisWayBy(_)
            | Amount::ManaPaidThisWayBy(_)
            | Amount::TimesResolvedThisTurn
            | Amount::SpellsCastBefore
            | Amount::YourInstantsAndSorceriesCastBefore
            | Amount::InstantsAndSorceriesCastBefore
            | Amount::GreatestDamageThisTurn
            | Amount::ModesChosen
            | Amount::TriggeringX
            | Amount::TriggeringTargets
            | Amount::ChosenNumber
            | Amount::DieResult
            | Amount::WereAttached(_)
            | Amount::WerePermanents(_)
            | Amount::Divided { .. }
            | Amount::DividedEvenly { .. }
            | Amount::ExcessDamage(_)
            | Amount::OfEach(_)
            | Amount::AsCast(_)
            | Amount::PlayersAttacked
            | Amount::AttachedToRecipient(_) => true,
            Amount::Count(objects)
            | Amount::GreatestSharingCreatureType(objects)
            | Amount::AbilitiesAmong(_, objects)
            | Amount::Greatest(_, objects)
            | Amount::Least(_, objects)
            | Amount::Distinct(_, objects)
            | Amount::AllCounters(objects)
            | Amount::MatchingManaValues(objects)
            | Amount::UnlockedDoors(objects)
            | Amount::BushidoPoints(objects)
            | Amount::DamageTakenThisTurn(objects)
            | Amount::TimesRegeneratedThisTurn(objects) => objects.needs_a_resolution(),
            Amount::DamageTakenFromThisTurn { victim, by } => {
                victim.needs_a_resolution() || by.needs_a_resolution()
            }
            Amount::DamageTakenThisTurnFrom(victim, _) => victim.needs_a_resolution(),
            Amount::Times(_, amount)
            | Amount::Plus(_, amount)
            | Amount::AtMost(_, amount)
            | Amount::DividedBy { of: amount, .. }
            | Amount::Half { of: amount, .. }
            | Amount::Fraction { of: amount, .. } => amount.needs_a_resolution(),
            Amount::PlayerCounters(players, _)
            | Amount::Life(players)
            | Amount::UnspentMana(players)
            | Amount::UnspentManaOf(players, _)
            | Amount::Devotion { players, .. }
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
            | Amount::Party(players) => players.needs_a_resolution(),
            Amount::Most(players, amount)
            | Amount::Fewest(players, amount)
            | Amount::PlayersWithMore(players, amount)
            | Amount::PlayersWithAtLeastMore(players, _, amount) => {
                players.needs_a_resolution() || amount.needs_a_resolution()
            }
            Amount::Difference(from, less)
            | Amount::AbsoluteDifference(from, less)
            | Amount::Sum(from, less)
            | Amount::Quotient(from, less) => {
                from.needs_a_resolution() || less.needs_a_resolution()
            }
            Amount::PlayersWho(players, condition) => {
                players.needs_a_resolution() || condition.needs_a_resolution()
            }
            Amount::If {
                condition,
                then,
                otherwise,
            } => {
                condition.needs_a_resolution()
                    || then.needs_a_resolution()
                    || otherwise.needs_a_resolution()
            }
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
            | Amount::TypeWordCount(objects) => objects.needs_a_resolution(),
            Amount::NameStickers { on, metric } => match on {
                Some(objects) => {
                    objects.needs_a_resolution()
                        || matches!(metric, crate::NameMetric::BeginsChosen)
                }
                None => true,
            },
            Amount::StickerTotal { on, .. } => on.needs_a_resolution(),
        }
    }
}
