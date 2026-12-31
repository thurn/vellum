//! Rendering "less to cast for each ..." cost reductions.

use super::super::super::Ctx;
use crate::effect::{Amount, Objects, PaidAmount, Players};

impl Ctx {
    /// "{U} less to cast for each land you control with a flood counter on it".
    pub(super) fn less_mana_for_each(&mut self, mana: &crate::ManaCost, amount: Amount) -> String {
        let mana = super::super::super::words::mana_text(*mana);
        let generic = self.less_by(amount, "cast");
        match generic.strip_prefix("{1}") {
            Some(for_each) => format!("{mana}{for_each}"),
            None => format!("{mana} less to cast for each {generic}"),
        }
    }

    /// "{1} less to cast for each [object]", or "{X} less to cast, where X is [amount]".
    pub(in crate::render) fn less_by(&mut self, amount: Amount, action: &str) -> String {
        match amount {
            // "For each counter among players and permanents".
            Amount::Sum(
                Amount::AllPlayerCounters(Players::EachPlayer),
                Amount::AllCounters(Objects::All {
                    filter: crate::Filter::Any,
                    ..
                }),
            ) => format!("{{1}} less to {action} for each counter among players and permanents"),
            Amount::Tally(Players::You, crate::Tally::CardsDrawn, crate::Span::ThisTurn) => {
                format!("{{1}} less to {action} for each card you've drawn this turn")
            }
            Amount::Tally(
                Players::EachPlayer,
                crate::Tally::CreaturesAttacked,
                crate::Span::ThisTurn,
            ) => format!("{{1}} less to {action} for each creature that attacked this turn"),
            Amount::Tally(
                Players::EachOpponent,
                crate::Tally::SpellsCast,
                crate::Span::ThisTurn,
            ) => {
                format!("{{1}} less to {action} for each spell your opponents have cast this turn")
            }
            Amount::Tally(Players::You, crate::Tally::OpponentsAttacked, crate::Span::ThisTurn) => {
                format!("{{1}} less to {action} for each opponent you attacked this turn")
            }
            Amount::Tally(Players::You, crate::Tally::SacrificedTypes, crate::Span::ThisTurn) => {
                format!(
                    "{{1}} less to {action} for each card type among permanents you've sacrificed this turn"
                )
            }
            Amount::Times(
                n,
                Amount::Tally(Players::You, crate::Tally::CardsDiscarded, crate::Span::ThisTurn),
            ) => format!("{{{n}}} less to {action} for each card you've discarded this turn"),
            // Read before the spell itself is counted, as it becomes cast: "each other spell".
            Amount::Times(
                n,
                Amount::Tally(Players::EachPlayer, crate::Tally::SpellsCast, crate::Span::ThisTurn),
            ) => format!("{{{n}}} less to {action} for each other spell cast this turn"),
            Amount::CommanderCasts(Players::You) => format!(
                "{{1}} less to {action} for each time you've cast your commander from the command \
                 zone this game"
            ),
            Amount::CastsOfCommander(_) => format!(
                "{{1}} less to {action} for each time it's been cast from the command zone this game"
            ),
            Amount::Count(objects @ Objects::InZoneOf { .. })
                if let Some(cards) = self.types_or_adventures(*objects) =>
            {
                format!("{{X}} less to {action}, where X is the number of {cards}")
            }
            Amount::Count(objects) => {
                let mut each = self.one_of_counted(*objects);
                // "for each creature on the battlefield", where no controller names the zone.
                if matches!(
                    objects,
                    Objects::All {
                        zone: crate::Zone::Battlefield,
                        ..
                    }
                ) && !each.contains(" control")
                    && !each.contains(" on the battlefield")
                {
                    each.push_str(" on the battlefield");
                }
                format!("{{1}} less to {action} for each {each}")
            }
            // "For each creature type among creatures you control".
            Amount::Distinct(crate::Quality::CreatureType, objects) => format!(
                "{{1}} less to {action} for each creature type among {}",
                self.counted_objects(*objects)
            ),
            Amount::Counters(objects, kind) => format!(
                "{{1}} less to {action} for each {} counter on {}",
                kind.name(),
                self.objects(objects)
            ),
            // "For each card type among cards in your graveyard".
            Amount::Distinct(crate::Quality::CardType, objects) => format!(
                "{{1}} less to {action} for each card type among {}",
                self.counted_objects(*objects)
            ),
            Amount::AllCounters(objects) => format!(
                "{{1}} less to {action} for each counter on {}",
                self.objects(*objects)
            ),
            _ if amount == crate::phrases::OPPONENTS_YOU_ARE_ATTACKING => {
                format!("{{1}} less to {action} for each opponent you're attacking")
            }
            // "This ability costs {3} less to activate if you attacked with a Spacecraft this
            // turn.": a printed number under a condition, and nothing without it.
            Amount::PlayerCounters(Players::You, kind) => format!(
                "{{1}} less to {action} for each {} counter you have",
                kind.name()
            ),
            Amount::If {
                condition,
                then: Amount::Fixed(n),
                otherwise: Amount::Fixed(0),
            } => {
                let condition = self.condition(*condition);
                format!("{{{n}}} less to {action} if {condition}")
            }
            other @ (Amount::Fixed(_)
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
            | Amount::BasePower(_)
            | Amount::OfEach(_)
            | Amount::Toughness(_)
            | Amount::Devoured(_)
            | Amount::DevouredMatching(..)
            | Amount::TimesMutated(_)
            | Amount::Divided { .. }
            | Amount::DividedEvenly { .. }
            | Amount::PlayersAttacked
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
            | Amount::UnspentMana(_)
            | Amount::UnspentManaOf(..)
            | Amount::ExcessDamage(_)
            | Amount::GreatestSharingCreatureType(_)
            | Amount::AbilitiesAmong(..)
            | Amount::UnlockedDoors(_)
            | Amount::MatchingManaValues(_)
            | Amount::AllPlayerCounters(_)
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
            | Amount::If { .. }) => {
                format!("{{X}} less to {action}, where X is {}", self.amount(other))
            }
        }
    }
}
