//! Whether a [`Condition`] means something only as a spell or ability resolves.

use super::Condition;
#[cfg(doc)]
use crate::effect::Objects;

impl Condition {
    /// Whether this means something only a resolving spell or ability has
    /// ([`Objects::needs_a_resolution`]): whether an instruction before did anything, or an
    /// expression of it that does. A cost paid is none: a permanent remembers what its spell
    /// paid.
    #[allow(clippy::too_many_lines, reason = "one arm per condition")]
    pub const fn needs_a_resolution(&self) -> bool {
        match self {
            Condition::Did
            | Condition::DidEach
            | Condition::SharesProducedColor(_)
            | Condition::PowerBecameThisWay(_)
            | Condition::SearchedLibraryThisWay
            | Condition::DealtDamageToPlayer
            | Condition::WonFlip
            | Condition::WonClash
            | Condition::HasChosenName(_)
            | Condition::FirstCastThisTurn { .. }
            | Condition::AsCast(_)
            | Condition::PlacedSticker(_)
            | Condition::RolledAtLeast(_)
            | Condition::ReturnedLandHadNonbasicType
            | Condition::RolledDoubles
            | Condition::WouldDestroy { .. }
            | Condition::ExiledMatching(_) => true,
            Condition::Paid(_)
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
            | Condition::FirstOfTurn(_)
            | Condition::EnteredOrCastFromYour(_)
            | Condition::DamageHistory(_)
            | Condition::EnteredUncast
            | Condition::DealtCombatDamageWithTypeOfThis
            | Condition::ItIs(_)
            | Condition::GuessedInDraft(_) => false,
            Condition::During { turn, .. } => match turn {
                Some(players) => players.needs_a_resolution(),
                None => false,
            },
            Condition::MeldPair(partner) => partner.needs_a_resolution(),
            Condition::IsPlayer(who, among) => {
                who.needs_a_resolution() || among.needs_a_resolution()
            }
            Condition::AttackedPlayerThisTurn { attacker, defender }
            | Condition::AttackedPlayerThisTurnWith {
                attacker, defender, ..
            } => attacker.needs_a_resolution() || defender.needs_a_resolution(),
            Condition::PlayerCastSameNameThisTurn(players, objects) => {
                players.needs_a_resolution() || objects.needs_a_resolution()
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
            | Condition::SacrificedThisTurn(players, _) => players.needs_a_resolution(),
            Condition::CrewedThisTurnBy(filter) | Condition::UnattachedFrom(filter) => {
                filter.needs_a_resolution()
            }
            Condition::Compare(left, _, right) => {
                left.needs_a_resolution() || right.needs_a_resolution()
            }
            Condition::PutCounterThisTurn(players, objects, _) => {
                players.needs_a_resolution() || objects.needs_a_resolution()
            }
            Condition::ShareNameAtLeast { among, .. } => among.needs_a_resolution(),
            Condition::Is(objects, filter) | Condition::CardIs(objects, filter) => {
                objects.needs_a_resolution() || filter.needs_a_resolution()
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
            | Condition::CardsAboveInGraveyard(objects, ..)
            | Condition::CardDirectlyAboveInGraveyard(objects, _)
            | Condition::AllShareCardType(objects)
            | Condition::ShareColor(objects)
            | Condition::SameColors(objects)
            | Condition::WasControlledBy(objects, _)
            | Condition::AnyWasControlledBy(objects, _) => objects.needs_a_resolution(),
            Condition::Not(condition) => condition.needs_a_resolution(),
            Condition::All(conditions) | Condition::Any(conditions) => {
                let mut i = 0;
                while i < conditions.len() {
                    if conditions[i].needs_a_resolution() {
                        return true;
                    }
                    i += 1;
                }
                false
            }
        }
    }
}
