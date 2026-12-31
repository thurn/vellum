//! Walking a [`Condition`].

use super::{Node, Visit};
use crate::effect::Condition;
use crate::effect::Objects;

impl Condition {
    /// Calls `visit` with this condition and then with every part inside it.
    #[allow(clippy::too_many_lines)] // One exhaustive match, an arm per condition.
    pub fn walk(&self, visit: Visit) {
        visit(Node::Condition(self));
        match self {
            Condition::SharesProducedColor(objects) => objects.walk(visit),
            Condition::CardsAboveInGraveyard(objects, filter, _)
            | Condition::CardDirectlyAboveInGraveyard(objects, filter) => {
                objects.walk(visit);
                filter.walk(visit);
            }
            Condition::Did
            | Condition::DidEach
            | Condition::PowerBecameThisWay(_)
            | Condition::SearchedLibraryThisWay
            | Condition::DealtDamageToPlayer
            | Condition::WonFlip
            | Condition::WonClash
            | Condition::RolledDoubles
            | Condition::PlacedSticker(_)
            | Condition::RolledAtLeast(_)
            | Condition::AbilityNotUsedThisTurn
            | Condition::ActivatedAtLeastThisTurn(_)
            | Condition::CycledThisNameAtLeast(_)
            | Condition::OneSourceDealtAtLeast(_)
            | Condition::CastAnotherOfThisName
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
            | Condition::FirstOfTurn(_)
            | Condition::DealtCombatDamageWithTypeOfThis
            | Condition::During { turn: None, .. } => {}
            Condition::During {
                turn: Some(players),
                ..
            }
            | Condition::DrewInDrawStep(players)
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
            | Condition::AttackedWithTotalPower(players, _)
            | Condition::AttackedWithThis(players)
            | Condition::DealtCombatDamageByThis(players)
            | Condition::CastSpellOfColor(players, _) => players.walk(visit),
            Condition::AttackedPlayerThisTurn {
                attacker: first,
                defender: second,
            }
            | Condition::IsPlayer(first, second) => {
                first.walk(visit);
                second.walk(visit);
            }
            Condition::AttackedPlayerThisTurnWith {
                attacker,
                filter,
                defender,
            } => {
                attacker.walk(visit);
                filter.walk(visit);
                defender.walk(visit);
            }
            Condition::CastSpellThisTurn(players, filter)
            | Condition::AttackedWith(players, filter)
            | Condition::AttackedWithAtLeast(players, filter, _)
            | Condition::PutCounterOnThisTurn(players, filter)
            | Condition::AttackedWithThisCombat(players, filter)
            | Condition::DealtCombatDamageBy {
                players,
                sources: filter,
            }
            | Condition::DealtCombatDamageWith {
                players,
                sources: filter,
            }
            | Condition::SacrificedThisTurn(players, filter)
            | Condition::EnteredThisTurnUnder {
                players, filter, ..
            }
            | Condition::EnteredLastTurnUnder {
                players, filter, ..
            } => {
                players.walk(visit);
                filter.walk(visit);
            }
            // It reads what the cost returned, as an expression that names that does.
            Condition::ReturnedLandHadNonbasicType => {
                Objects::Paid(crate::CostAction::ReturnToHand).walk(visit);
            }
            Condition::CrewedThisTurnBy(filter)
            | Condition::CastAnother(filter)
            | Condition::UnattachedFrom(filter) => {
                filter.walk(visit);
            }
            Condition::FirstCastThisTurn { filters, .. } => {
                for filter in *filters {
                    filter.walk(visit);
                }
            }
            Condition::Compare(left, _, right) => {
                left.walk(visit);
                right.walk(visit);
            }
            Condition::ShareNameAtLeast { among, .. } => among.walk(visit),
            Condition::Is(objects, filter) | Condition::CardIs(objects, filter) => {
                objects.walk(visit);
                filter.walk(visit);
            }
            Condition::PutCounterThisTurn(players, objects, _) => {
                players.walk(visit);
                objects.walk(visit);
            }
            Condition::EnteredThisTurn(objects)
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
            | Condition::ShareCardType(objects)
            | Condition::AllShareCardType(objects)
            | Condition::ShareColor(objects)
            | Condition::SameColors(objects)
            | Condition::HasChosenName(objects) => {
                objects.walk(visit);
            }
            Condition::DamageHistory(damage) => {
                if let Some(spells) = damage.spells() {
                    spells.walk(visit);
                }
            }
            Condition::WouldDestroy { spell, objects } => {
                spell.walk(visit);
                objects.walk(visit);
            }
            Condition::PlayerCastSameNameThisTurn(players, objects) => {
                players.walk(visit);
                objects.walk(visit);
            }
            Condition::EnteredOrCastFromYour(_) | Condition::EnteredUncast => {
                Objects::TriggeredOn.walk(visit);
            }
            Condition::WasControlledBy(objects, players)
            | Condition::AnyWasControlledBy(objects, players) => {
                objects.walk(visit);
                players.walk(visit);
            }
            Condition::MeldPair(partner) => partner.walk(visit),
            Condition::ExiledMatching(filter) => filter.walk(visit),
            Condition::Not(condition) | Condition::AsCast(condition) => condition.walk(visit),
            Condition::All(conditions) | Condition::Any(conditions) => {
                for condition in *conditions {
                    condition.walk(visit);
                }
            }
        }
    }
}
