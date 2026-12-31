//! Which conditions read what the layers themselves settle.
//!
//! Implements: none. Reads static ability conditions.

use vellum_card::{Amount, Condition, PaidAmount, Players};

use super::{Counted, counted};

/// The condition of `ability`'s trigger, if it is a state trigger (see CR 603.8).
pub fn state_condition(ability: &vellum_card::Ability) -> Option<&'static Condition> {
    ability.trigger()?.state_condition()
}

/// Whether `condition` reads the layers' own results: whether the permanent with the ability
/// passes a filter, how many permanents do, what its controller has in hand or in their
/// graveyard, or who its controller is ("during your turn", "your life total"). Such a
/// condition is read as its effect's layer applies, after the preceding layers have settled
/// the characteristics it needs. "You" is the permanent's controller after layer 2
/// applies, so a permanent another player gained control of reads its new controller's
/// turn and life.
#[allow(clippy::too_many_lines, reason = "one arm per condition")]
pub fn reads_results(condition: &Condition) -> bool {
    match condition {
        // A pair holds while both are creatures one player controls (see CR 702.95e), which
        // layers 2 and 4 settle.
        Condition::Is(..)
        // Whose library "the top card of your library" is in.
        | Condition::CardIs(..)
        // The permanents' colors, which layer 5 settles.
        | Condition::ChosenColorMostCommon
        | Condition::MostCommonColor(_)
        | Condition::TurnOf(_)
        | Condition::CastSpellThisTurn(..)
        | Condition::AttackedWithAtLeast(..)
        | Condition::PutCounterOnThisTurn(..)
        | Condition::EnteredThisTurnUnder { .. }
        | Condition::During { .. }
        | Condition::Paired(_)
        | Condition::Holds(
            Players::You,
            vellum_card::PlayerDesignation::CitysBlessing
            | vellum_card::PlayerDesignation::EnduringStory
            | vellum_card::PlayerDesignation::Monarch,
        )
        | Condition::CompletedDungeon(Players::You) => true,
        Condition::Compare(left, _, right) => {
            amount_reads_results(left) || amount_reads_results(right)
        }
        Condition::Not(condition) => reads_results(condition),
        Condition::All(conditions) | Condition::Any(conditions) => {
            conditions.iter().any(reads_results)
        }
        Condition::Paid(_)
        | Condition::EnteredLastTurnUnder { .. }
        | Condition::PairedWithSoulbond(_)
        | Condition::SpentMana(_)
        | Condition::ActivationSpentFrom(_)
        | Condition::SpentSnowMana
        | Condition::SpentSnowManaOfSpellsColor
        | Condition::UnattachedFrom(_)
        | Condition::ReturnedLandHadNonbasicType
        | Condition::ActivationCostHasX
        | Condition::ActivationCostHasTap
        | Condition::AnotherPlayerSpentManaToCast
        | Condition::RemovedLoyaltyAtLeast(_)
        | Condition::ExploitedByThis
        | Condition::EnteredWithThisAbility
        | Condition::AbilityNotUsedThisTurn
        | Condition::CameUnderControlThisTurn
        | Condition::ControlledSinceYourTurnBegan
        | Condition::EchoDue
        | Condition::WasBlockingAtDeath
        | Condition::PlayedLandThisTurn
        | Condition::StartingDeckAtLeast(_)
        | Condition::CardsAboveInGraveyard(..)
        | Condition::CardDirectlyAboveInGraveyard(..)
        | Condition::HasAnotherActivatedAbility
        | Condition::TributeNotPaid
        | Condition::ItIs(_)
        | Condition::GuessedInDraft(_)
        | Condition::Did
        | Condition::DidEach
        | Condition::SharesProducedColor(_)
        | Condition::PowerBecameThisWay(_) | Condition::SearchedLibraryThisWay
        | Condition::DealtDamageToPlayer
        | Condition::WonFlip
        | Condition::WonClash
        | Condition::PlacedSticker(_)
        | Condition::RolledAtLeast(_)
        | Condition::WasCastWith(..)
        | Condition::EnteredThisTurn(_)
        | Condition::FirstTimeTappedThisTurn(_)
        | Condition::FirstCountersThisTurn(_)
        | Condition::FirstCountersOfKindThisTurn(..)
        | Condition::ReceivedCounterThisTurn(_)
        | Condition::PutCounterThisTurn(..)
        | Condition::StartedTurnUntapped(_)
        | Condition::OnBattlefield(_)
        | Condition::StrictlyGreatestPower(_)
        | Condition::Cast(_)
        | Condition::CastFrom(..)
        | Condition::EnteredOrCastFromYour(_)
        | Condition::EnteredUncast
        | Condition::ChoseOtherRingBearer
        | Condition::AttackingDesignation(_)
        | Condition::IsExtraTurn
        | Condition::DeclareAttackersWithMultipleDefenders
        | Condition::YouDiscarded(_)
        | Condition::Monstrous(_)
        | Condition::HasGranted { .. }
        | Condition::AttackingBattle(_)
        | Condition::AttackingAlone(_)
        | Condition::AttackingThatPlayerAlone(_)
        | Condition::DefenderAtMaxOpponentLife
        | Condition::FoughtAlone(_)
        | Condition::Sacrificed(_)
        | Condition::AttackedOrBlockedThisCombat(_)
        | Condition::HadToAttackThisCombat(_)
        | Condition::AttackedAlongside(..)
        | Condition::AttackedBattleThisTurn(_)
        | Condition::DealtCombatDamageToCreatureThisTurn(_)
        | Condition::DamagedAnotherCreatureThisTurn(_)
        | Condition::FoughtThisTurn(_)
        | Condition::ReceivedExcessThisTurn(_)
        | Condition::ColoredManaSymbolsAtLeast(..)
        | Condition::HasSingleTarget(_)
        | Condition::TargetsControlledCommander(_)
        | Condition::WouldDestroy { .. }
        | Condition::ControlsNoneOf(_)
        | Condition::Renowned(_)
        | Condition::WasControlledBy(..)
        | Condition::AnyWasControlledBy(..)
        | Condition::RolledDoubles
        | Condition::ExiledMatching(_)
        | Condition::HasChosenName(_)
        | Condition::DrewInDrawStep(_)
        | Condition::HadNoCardsInHandAtTurnStart(_)
        | Condition::BeganAsMonarch(_)
        | Condition::PlayerCastSameNameThisTurn(..)
        | Condition::DamageHistory(_)
        | Condition::BentAll(_)
        | Condition::FaceDownPlay(_)
        | Condition::FirstOfTurn(_)
        | Condition::StartingPlayer(_)
        | Condition::IsPlayer(..)
        | Condition::Holds(..)
        | Condition::RingTempted { .. }
        | Condition::TurnsBegun(..)
        | Condition::BegunExtraTurnThisGame(_)
        | Condition::CompletedDungeon(_)
        | Condition::CompletedDungeonNamed(..)
        | Condition::CastSpellOfColor(..)
        | Condition::AttackedWith(..)
        | Condition::SacrificedThisTurn(..)
        | Condition::DealtExcessDamage(_)
        | Condition::ActivatedAtLeastThisTurn(_)
        | Condition::CycledThisNameAtLeast(_)
        | Condition::OneSourceDealtAtLeast(_)
        | Condition::CastAnotherOfThisName
        | Condition::CastAnother(_)
        | Condition::CrewedThisTurnBy(_)
        | Condition::ShareNameAtLeast { .. }
        | Condition::ShareCardType(_)
        | Condition::AllShareCardType(_)
        | Condition::ShareColor(_)
        | Condition::SameColors(_)
        | Condition::FirstCastThisTurn { .. }
        | Condition::AsCast(_)
        | Condition::AttackedWithThisCombat(..)
        | Condition::AttackedWithTotalPower(..)
        | Condition::AttackedWithThis(..)
        | Condition::DealtCombatDamageBy { .. }
        | Condition::DealtCombatDamageWith { .. }
        | Condition::DealtCombatDamageWithTypeOfThis
        | Condition::DealtCombatDamageByThis(_)
        | Condition::BeenAttackedThisStep(_)
        | Condition::AttackedYouLastTurn(_)
        | Condition::AttackedYouThisCombat(_)
        | Condition::HigherLifeThanAnotherOpponent(_)
        | Condition::AttackedPlayerThisTurn { .. }
        | Condition::AttackedPlayerThisTurnWith { .. }
        | Condition::MeldPair(_)
        | Condition::Token(_) => false,
    }
}

/// [`amount_reads_results`] out of line, for the amount inside a sum.
#[cold]
#[inline(never)]
fn sum_reads_results(amount: &Amount) -> bool {
    amount_reads_results(amount)
}

/// Whether `amount`, one a condition compares, is read of the layers' own results.
#[inline]
fn amount_reads_results(amount: &Amount) -> bool {
    if let Amount::Plus(_, amount) = amount {
        return sum_reads_results(amount);
    }
    // A tally is read of the controller after layer 2, as a life total is.
    if matches!(amount, Amount::Tally(..)) {
        return true;
    }
    matches!(
        amount,
        Amount::Count(_)
            | Amount::CompletedDungeonsDistinct(_)
            | Amount::PlayersLost
            | Amount::RemovedFromDraft(_)
            | Amount::HighestNotedInDraft(_)
            | Amount::Counters(vellum_card::Objects::All { .. }, _)
            | Amount::AllCounters(vellum_card::Objects::All { .. })
            | Amount::Distinct(
                vellum_card::Quality::CardType
                    | vellum_card::Quality::CounterKind
                    | vellum_card::Quality::ManaValue,
                _,
            )
            | Amount::Life(_)
            | Amount::NotedLifeTotal(_)
            | Amount::Paid(PaidAmount::LifePaidToActivate(_) | PaidAmount::EntryLifePaid(_))
            | Amount::PlayerCounters(..)
            | Amount::StartingLife(_)
            | Amount::LifeAsTurnBegan(_)
            | Amount::UntappedLandsAsTurnBegan(_)
            | Amount::LandsPlayedThisTurn(_)
            | Amount::Fewest(..)
            | Amount::PlayersWithMore(..)
            | Amount::PlayersWithAtLeastMore(..)
            | Amount::PlayersWho(..)
            | Amount::Most(..)
            | Amount::UnspentMana(_)
            | Amount::UnspentManaOf(..)
            | Amount::Devotion { .. }
            | Amount::UnlockedDoors(_)
    ) && matches!(
        counted(amount),
        Some(
            Counted::Permanents(_)
                | Counted::Others(_)
                | Counted::ControlledBy(..)
                | Counted::MostOpposingPermanents(_)
                | Counted::ExiledWithThisTypes
                | Counted::ExiledWithThis(_)
                | Counted::Hand
                | Counted::FewestOpposingHand
                | Counted::MostOpposingHand
                | Counted::Library
                | Counted::SmallestLibrary
                | Counted::GraveyardCards(..)
                | Counted::MostOpposingGraveyard(_)
                | Counted::OwnedInExile(..)
                | Counted::GraveyardTypes(_)
                | Counted::GraveyardManaValues(_)
                | Counted::Life
                | Counted::LifeTimes(_)
                | Counted::StartingLife
                | Counted::LowestOpposingLife
                | Counted::AtLife(_)
                | Counted::PlayerCounters(_)
                | Counted::MostOpposingCounters(_)
                | Counted::UnspentMana(_)
                | Counted::Devotion(_)
                | Counted::CompletedDungeons
                | Counted::CounterKinds(_)
                | Counted::CountersOn(..)
                | Counted::CountersAmong(_)
                | Counted::UnlockedDoors(_)
        )
    )
}
