//! Whether a [`Condition`] reads the object a cost took.

use super::Condition;
#[cfg(doc)]
use crate::effect::Objects;
use crate::effect::operands::filter_names_paid;

impl Condition {
    /// Whether it reads what a cost took ([`Objects::Paid`]).
    #[allow(clippy::too_many_lines)] // One exhaustive match over the conditions.
    pub const fn names_paid(&self) -> bool {
        match self {
            Condition::Did
            | Condition::DidEach
            | Condition::SharesProducedColor(_)
            | Condition::CrewedThisTurnBy(_)
            | Condition::PowerBecameThisWay(_)
            | Condition::SearchedLibraryThisWay
            | Condition::DealtDamageToPlayer
            | Condition::WonFlip
            | Condition::WonClash
            | Condition::Paid(_)
            | Condition::SpentMana(_)
            | Condition::ActivationSpentFrom(_)
            | Condition::SpentSnowMana
            | Condition::SpentSnowManaOfSpellsColor
            | Condition::ActivationCostHasX
            | Condition::ActivationCostHasTap
            | Condition::AnotherPlayerSpentManaToCast
            | Condition::RemovedLoyaltyAtLeast(_)
            | Condition::ExploitedByThis
            | Condition::EnteredWithThisAbility
            | Condition::AbilityNotUsedThisTurn
            | Condition::ActivatedAtLeastThisTurn(_)
            | Condition::CycledThisNameAtLeast(_)
            | Condition::OneSourceDealtAtLeast(_)
            | Condition::CastAnotherOfThisName
            | Condition::CastAnother(_)
            | Condition::EchoDue
            | Condition::WasBlockingAtDeath
            | Condition::PlayedLandThisTurn
            | Condition::StartingDeckAtLeast(_)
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
            | Condition::EnteredOrCastFromYour(_)
            | Condition::EnteredUncast
            | Condition::FirstOfTurn(_)
            | Condition::MeldPair(_)
            | Condition::FirstCastThisTurn { .. }
            | Condition::PlacedSticker(_)
            | Condition::RolledAtLeast(_)
            | Condition::DamageHistory(_)
            | Condition::DealtCombatDamageWithTypeOfThis
            | Condition::RolledDoubles
            | Condition::ExiledMatching(_) => false,
            Condition::During { turn, .. } => match turn {
                Some(players) => players.names_paid(),
                None => false,
            },
            Condition::IsPlayer(who, among) => who.names_paid() || among.names_paid(),
            Condition::AttackedPlayerThisTurn { attacker, defender }
            | Condition::AttackedPlayerThisTurnWith {
                attacker, defender, ..
            } => attacker.names_paid() || defender.names_paid(),
            Condition::WouldDestroy { spell, objects } => {
                spell.names_paid() || objects.names_paid()
            }
            Condition::PlayerCastSameNameThisTurn(players, objects) => {
                players.names_paid() || objects.names_paid()
            }
            Condition::DrewInDrawStep(players)
            | Condition::HadNoCardsInHandAtTurnStart(players)
            | Condition::BeganAsMonarch(players)
            | Condition::BentAll(players)
            | Condition::FaceDownPlay(players)
            | Condition::DealtExcessDamage(players)
            | Condition::BeenAttackedThisStep(players)
            | Condition::AttackedYouLastTurn(players)
            | Condition::AttackedYouThisCombat(players)
            | Condition::HigherLifeThanAnotherOpponent(players)
            | Condition::TurnOf(players)
            | Condition::StartingPlayer(players)
            | Condition::Holds(players, _)
            | Condition::RingTempted { players, .. }
            | Condition::TurnsBegun(players, ..)
            | Condition::BegunExtraTurnThisGame(players)
            | Condition::CompletedDungeon(players)
            | Condition::CompletedDungeonNamed(players, _)
            | Condition::CastSpellOfColor(players, _)
            | Condition::CastSpellThisTurn(players, _)
            | Condition::AttackedWith(players, _)
            | Condition::AttackedWithAtLeast(players, _, _)
            | Condition::PutCounterOnThisTurn(players, _)
            | Condition::AttackedWithThisCombat(players, _)
            | Condition::AttackedWithTotalPower(players, _)
            | Condition::AttackedWithThis(players)
            | Condition::DealtCombatDamageByThis(players)
            | Condition::DealtCombatDamageBy { players, .. }
            | Condition::DealtCombatDamageWith { players, .. }
            | Condition::EnteredThisTurnUnder { players, .. }
            | Condition::EnteredLastTurnUnder { players, .. }
            | Condition::SacrificedThisTurn(players, _) => players.names_paid(),
            Condition::ReturnedLandHadNonbasicType => true,
            Condition::UnattachedFrom(filter) => filter_names_paid(Some(filter)),
            Condition::Compare(left, _, right) => left.names_paid() || right.names_paid(),
            Condition::PutCounterThisTurn(players, objects, _) => {
                players.names_paid() || objects.names_paid()
            }
            Condition::ShareNameAtLeast { among, .. } => among.names_paid(),
            // "If its mana value is less than the sacrificed permanent's mana value".
            Condition::Is(objects, filter) | Condition::CardIs(objects, filter) => {
                objects.names_paid() || filter_names_paid(Some(filter))
            }
            Condition::CardsAboveInGraveyard(objects, ..)
            | Condition::CardDirectlyAboveInGraveyard(objects, _)
            | Condition::ShareCardType(objects)
            | Condition::AllShareCardType(objects)
            | Condition::ShareColor(objects)
            | Condition::SameColors(objects)
            | Condition::EnteredThisTurn(objects)
            | Condition::FirstTimeTappedThisTurn(objects)
            | Condition::FirstCountersThisTurn(objects)
            | Condition::FirstCountersOfKindThisTurn(objects, _)
            | Condition::ReceivedCounterThisTurn(objects)
            | Condition::WasCastWith(objects, _)
            | Condition::Token(objects)
            | Condition::StartedTurnUntapped(objects)
            | Condition::OnBattlefield(objects)
            | Condition::StrictlyGreatestPower(objects)
            | Condition::Cast(objects)
            | Condition::CastFrom(objects, _)
            | Condition::YouDiscarded(objects)
            | Condition::Monstrous(objects)
            | Condition::HasGranted {
                object: objects, ..
            }
            | Condition::AttackingBattle(objects)
            | Condition::AttackingAlone(objects)
            | Condition::AttackingThatPlayerAlone(objects)
            | Condition::FoughtAlone(objects)
            | Condition::Sacrificed(objects)
            | Condition::AttackedOrBlockedThisCombat(objects)
            | Condition::HadToAttackThisCombat(objects)
            | Condition::AttackedAlongside(objects, _)
            | Condition::AttackedBattleThisTurn(objects)
            | Condition::DealtCombatDamageToCreatureThisTurn(objects)
            | Condition::DamagedAnotherCreatureThisTurn(objects)
            | Condition::FoughtThisTurn(objects)
            | Condition::ReceivedExcessThisTurn(objects)
            | Condition::ColoredManaSymbolsAtLeast(objects, _)
            | Condition::HasSingleTarget(objects)
            | Condition::TargetsControlledCommander(objects)
            | Condition::ControlsNoneOf(objects)
            | Condition::Renowned(objects)
            | Condition::Paired(objects)
            | Condition::PairedWithSoulbond(objects)
            | Condition::WasControlledBy(objects, _)
            | Condition::AnyWasControlledBy(objects, _)
            | Condition::HasChosenName(objects) => objects.names_paid(),
            Condition::Not(condition) | Condition::AsCast(condition) => condition.names_paid(),
            Condition::All(conditions) | Condition::Any(conditions) => {
                let mut i = 0;
                while i < conditions.len() {
                    if conditions[i].names_paid() {
                        return true;
                    }
                    i += 1;
                }
                false
            }
        }
    }
}
