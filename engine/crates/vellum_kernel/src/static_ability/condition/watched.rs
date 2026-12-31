//! Which conditions of state triggers the layers watch, and which of those every like permanent
//! answers the same.
//!
//! Implements: none. Classifies state trigger conditions.

use vellum_card::Condition;

use super::super::GraveyardScope;
use super::compares;
use super::counted::{Counted, counted};

/// Whether a change in whether `condition` holds always marks the layer results stale, so
/// that a state trigger with it needs to be matched only after they were stored
/// (`vellum_rules`' `match_states`): a comparison of amounts as a static ability's "as long
/// as" reads them (`counted`), whose inputs the layers watch ([`super::Inputs::of`]), or a
/// combination of such comparisons. Each variant is placed here, so a new one must be.
#[allow(clippy::too_many_lines, reason = "one arm per condition")]
pub fn watched(condition: &Condition) -> bool {
    match condition {
        Condition::Compare(left, _, right) => counted(left).is_some() && counted(right).is_some(),
        Condition::Not(condition) => watched(condition),
        Condition::All(conditions) | Condition::Any(conditions) => conditions.iter().all(watched),
        Condition::Paid(_)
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
        | Condition::PowerBecameThisWay(_)
        | Condition::SearchedLibraryThisWay
        | Condition::DealtDamageToPlayer
        | Condition::WonFlip
        | Condition::WonClash
        | Condition::PlacedSticker(_)
        | Condition::RolledAtLeast(_)
        | Condition::WasCastWith(..)
        | Condition::Is(..)
        | Condition::CardIs(..)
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
        | Condition::Paired(_)
        | Condition::PairedWithSoulbond(_)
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
        | Condition::TurnOf(_)
        | Condition::Holds(..)
        | Condition::RingTempted { .. }
        | Condition::TurnsBegun(..)
        | Condition::BegunExtraTurnThisGame(_)
        | Condition::CompletedDungeon(_)
        | Condition::CompletedDungeonNamed(..)
        | Condition::CastSpellOfColor(..)
        | Condition::ChosenColorMostCommon
        | Condition::MostCommonColor(_)
        | Condition::CastSpellThisTurn(..)
        | Condition::AttackedWith(..)
        | Condition::AttackedWithAtLeast(..)
        | Condition::PutCounterOnThisTurn(..)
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
        | Condition::During { .. }
        | Condition::MeldPair(_)
        | Condition::EnteredThisTurnUnder { .. }
        | Condition::EnteredLastTurnUnder { .. }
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
        | Condition::Token(_) => false,
    }
}

/// Whether every permanent with the same card, ability and controller gets the same answer to
/// this state trigger's `condition`: it is [`watched`] and compares no counters, so it reads
/// only permanents through a filter, a life total or a hand size, all for the controller. Nor
/// does it count "another" permanent, which leaves out a different one for each.
pub fn shared(condition: &Condition) -> bool {
    watched(condition)
        && !compares(condition, &|n| {
            matches!(
                n,
                Counted::Counters(_)
                    | Counted::AllCounters
                    | Counted::Devoured
                    | Counted::Others(_)
                    | Counted::ControlledBy(..)
                    | Counted::GraveyardCards(GraveyardScope::AttachedController, _)
                    | Counted::ExiledWithThisTypes
                    | Counted::ExiledWithThis(_)
            )
        })
}
