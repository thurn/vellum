//! Which conditions a static ability can use.
//!
//! Implements: none. The parent module evaluates the conditions.

use vellum_card::{Condition, Filter, Objects, Players};

use super::{asked_of_top, counted, during_supported, flag_compared, turn_of};
use crate::static_ability::read_by_the_layers;

/// Whether [`holds`](super::holds) reads `condition`.
pub(crate) fn supported(condition: &Condition) -> bool {
    match condition {
        Condition::Paid(_)
        | Condition::OnBattlefield(Objects::This)
        | Condition::Monstrous(Objects::This)
        | Condition::Cast(Objects::This)
        | Condition::WasCast(Objects::This)
        // "As long as it attacked a battle this turn", marked as attackers are declared.
        | Condition::AttackedBattleThisTurn(Objects::This)
        // "As long as it's attacking alone", read of the attackers as they are now.
        | Condition::AttackingAlone(Objects::This)
        | Condition::Renowned(Objects::This)
        | Condition::Paired(Objects::This)
        // "As long as this Aura entered this turn", of the permanent with the ability.
        | Condition::EnteredThisTurn(Objects::This)
        // "As long as equipped creature is attacking", of the creature the permanent with the
        // ability is attached to.
        | Condition::Is(Objects::AttachedTo, Filter::Attacking)
        | Condition::Holds(
            Players::You,
            vellum_card::PlayerDesignation::CitysBlessing
            | vellum_card::PlayerDesignation::EnduringStory
            // The monarch's change marks the results stale (`State::crown_moved`).
            | vellum_card::PlayerDesignation::Monarch,
        )
        // "As long as you've completed a dungeon": completing one marks the results stale.
        | Condition::CompletedDungeon(Players::You)
        // Counted among the permanents' colors as the layers so far left them.
        | Condition::ChosenColorMostCommon
        | Condition::MostCommonColor(_)
        // "During extra turns", settled as the turn begins.
        | Condition::IsExtraTurn => true,
        Condition::Compare(..) if flag_compared(condition).is_some() => true,
        Condition::Compare(left, _, right) => counted(left).is_some() && counted(right).is_some(),
        Condition::Is(Objects::This | Objects::AttachedTo, filter) => read_by_the_layers(*filter),
        Condition::Not(condition) => supported(condition),
        Condition::All(conditions) | Condition::Any(conditions) => conditions.iter().all(supported),
        // "As long as you've cast an instant or sorcery spell this turn", noted as each spell
        // becomes cast. "As long as another Knight entered the battlefield under your control
        // this turn", noted as each permanent enters. "As long as you attacked with three or more
        // Merfolk this turn", noted as the attack is declared.
        Condition::TurnOf(players)
        | Condition::CastSpellThisTurn(players, _)
        | Condition::AttackedWithAtLeast(players, _, _)
        | Condition::PutCounterOnThisTurn(players, _)
        | Condition::EnteredThisTurnUnder { players, .. } => turn_of(*players).is_some(),
        Condition::During { turn, .. } => during_supported(*turn),
        // "As long as the top card of your library is black".
        Condition::CardIs(..) => asked_of_top(condition).is_some(),
        Condition::AbilityNotUsedThisTurn
        | Condition::EchoDue
        | Condition::WasBlockingAtDeath
        | Condition::PlayedLandThisTurn
        | Condition::StartingDeckAtLeast(_)
        | Condition::CardsAboveInGraveyard(..)
        | Condition::CardDirectlyAboveInGraveyard(..)
        | Condition::CameUnderControlThisTurn
        | Condition::ControlledSinceYourTurnBegan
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
        | Condition::Is(..)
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
        | Condition::WasCast(_)
        | Condition::CastFrom(..)
        | Condition::EnteredOrCastFromYour(_)
        | Condition::EnteredUncast
        | Condition::ChoseOtherRingBearer
        | Condition::EnteredLastTurnUnder { .. }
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
        | Condition::AnyWasControlledBy(..) | Condition::ExiledMatching(_)
        | Condition::RolledDoubles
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
        | Condition::AttackingDesignation(_)
        | Condition::RingTempted { .. }
        | Condition::TurnsBegun(..)
        | Condition::BegunExtraTurnThisGame(_)
        | Condition::CompletedDungeon(_)
        | Condition::CompletedDungeonNamed(..)
        | Condition::CastSpellOfColor(..)
        | Condition::AttackedWith(..)
        | Condition::AttackedWithThisCombat(..)
        | Condition::AttackedWithTotalPower(..)
        | Condition::AttackedWithThis(..)
        | Condition::DealtCombatDamageBy { .. }
        | Condition::DealtCombatDamageWith { .. }
        | Condition::DealtCombatDamageWithTypeOfThis
        | Condition::DealtCombatDamageByThis(_)
        | Condition::BeenAttackedThisStep(_)
        | Condition::DeclareAttackersWithMultipleDefenders
        | Condition::AttackedYouLastTurn(_)
        | Condition::AttackedYouThisCombat(_)
        | Condition::HigherLifeThanAnotherOpponent(_)
        | Condition::AttackedPlayerThisTurn { .. }
        | Condition::AttackedPlayerThisTurnWith { .. }
        | Condition::MeldPair(_)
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
