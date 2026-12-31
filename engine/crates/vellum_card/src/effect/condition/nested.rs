//! The conditions that a condition is made of.

use super::Condition;

impl Condition {
    /// Whether `test` holds of this condition or of one it is made of.
    #[allow(clippy::too_many_lines, reason = "one arm per condition")]
    pub fn any(&self, test: &impl Fn(&Condition) -> bool) -> bool {
        test(self)
            || match *self {
                Condition::Not(condition) | Condition::AsCast(condition) => condition.any(test),
                Condition::All(conditions) | Condition::Any(conditions) => {
                    conditions.iter().any(|condition| condition.any(test))
                }
                Condition::Did
                | Condition::DidEach
                | Condition::SharesProducedColor(_)
                | Condition::WasCastWith(..)
                | Condition::PowerBecameThisWay(_)
                | Condition::SearchedLibraryThisWay
                | Condition::DealtDamageToPlayer
                | Condition::Paid(_)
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
                | Condition::ChoseOtherRingBearer
                | Condition::AttackingDesignation(_)
                | Condition::IsExtraTurn
                | Condition::DefenderAtMaxOpponentLife
                | Condition::DeclareAttackersWithMultipleDefenders
                | Condition::ChosenColorMostCommon
                | Condition::MostCommonColor(_)
                | Condition::ItIs(_)
                | Condition::GuessedInDraft(_)
                | Condition::Compare(..)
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
                | Condition::Token(_)
                | Condition::Cast(_)
                | Condition::CastFrom(..)
                | Condition::EnteredOrCastFromYour(_)
                | Condition::EnteredUncast
                | Condition::YouDiscarded(_)
                | Condition::Monstrous(_)
                | Condition::HasGranted { .. }
                | Condition::AttackingBattle(_)
                | Condition::AttackingAlone(_)
                | Condition::AttackingThatPlayerAlone(_)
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
                | Condition::WonFlip
                | Condition::WonClash
                | Condition::MeldPair(_)
                | Condition::DrewInDrawStep(_)
                | Condition::HadNoCardsInHandAtTurnStart(_)
                | Condition::BeganAsMonarch(_)
                | Condition::PlayerCastSameNameThisTurn(..)
                | Condition::DamageHistory(_)
                | Condition::BentAll(_)
                | Condition::FaceDownPlay(_)
                | Condition::TurnOf(_)
                | Condition::BeenAttackedThisStep(_)
                | Condition::AttackedYouLastTurn(_)
                | Condition::AttackedYouThisCombat(_)
                | Condition::HigherLifeThanAnotherOpponent(_)
                | Condition::AttackedPlayerThisTurn { .. }
                | Condition::AttackedPlayerThisTurnWith { .. }
                | Condition::During { .. }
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
                | Condition::PlacedSticker(_)
                | Condition::RolledAtLeast(_) => false,
            }
    }
}
