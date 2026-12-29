//! Which conditions static abilities can use, what they read, and how to evaluate them.
//! State triggers use the same dependency tracking when the layers watch their conditions.
//!
//! Implements: none. Validates and reads static ability and state trigger conditions.

use vellum_card::{Amount, Comparison, Condition, CounterKind, Filter, Objects, Players, Zone};

use crate::layout::Layout;
use crate::player::Player;
use crate::state::State;

mod counted;

use counted::{Counted, counted, different_powers, flag_compared, player_counters};

use super::mentions::{
    mentions_attacking, mentions_block, mentions_counter, mentions_entered, mentions_tapped,
};
use super::player_totals::each_total;
use super::{Inputs, LayerResults, read_by_the_layers};

mod after_layers;
mod library_top;
mod results;
mod turns;
mod watched;

pub use after_layers::{reads_keywords, reads_only_controller};
pub(crate) use after_layers::{supported_after_layers, supported_once};
pub use counted::NamedPlayer;
use library_top::asked_of_top;
pub use results::{reads_results, state_condition};
use turns::{asks_step, asks_turn, during, during_supported, is_turn_of, turn_of};
pub use watched::{shared, watched};

/// Whether `condition` asks a filter predicate of the permanent with the ability or of the
/// permanents it counts.
#[allow(clippy::too_many_lines, reason = "one arm per condition")]
pub(super) fn reads_filter(condition: &Condition, mentions: fn(Filter) -> bool) -> bool {
    match condition {
        Condition::Is(_, filter) | Condition::CardIs(_, filter) => mentions(*filter),
        Condition::Compare(..) => compares(condition, &|n| {
            matches!(
                n,
                Counted::Permanents(f)
                    | Counted::Others(f)
                    | Counted::ControlledBy(_, f)
                    | Counted::CounterKinds(f)
                    | Counted::UnlockedDoors(f)
                    | Counted::CountersOn(f, _)
                    | Counted::CountersAmong(f)
                    if mentions(*f)
            )
        }),
        Condition::Not(condition) => reads_filter(condition, mentions),
        Condition::All(conditions) | Condition::Any(conditions) => conditions
            .iter()
            .any(|condition| reads_filter(condition, mentions)),
        Condition::Paid(_)
        | Condition::SpentMana(_)
        | Condition::ActivationSpentFrom(_)
        | Condition::SpentSnowMana
        | Condition::SpentSnowManaOfSpellsColor
        | Condition::UnattachedFrom(_)
        | Condition::ReturnedLandHadNonbasicType
        | Condition::ActivationCostHasX
        | Condition::ActivationCostHasTap
        | Condition::RemovedLoyaltyAtLeast(_)
        | Condition::ExploitedByThis
        | Condition::EnteredWithThisAbility
        | Condition::AbilityNotUsedThisTurn
        | Condition::CameUnderControlThisTurn
        | Condition::EchoDue
        | Condition::PlayedLandThisTurn
        | Condition::HasAnotherActivatedAbility
        | Condition::TributeNotPaid
        | Condition::ItIs(_)
        | Condition::Did
        | Condition::DidEach
        | Condition::PowerBecameThisWay(_)
        | Condition::DealtDamageToPlayer
        | Condition::WonFlip
        | Condition::WonClash
        | Condition::RolledAtLeast(_)
        | Condition::WasCastWith(..)
        | Condition::EnteredThisTurn(_)
        | Condition::FirstTimeTappedThisTurn(_)
        | Condition::FirstCountersThisTurn(_)
        | Condition::FirstCountersOfKindThisTurn(..)
        | Condition::ReceivedCounterThisTurn(_)
        | Condition::PutCounterThisTurn(..)
        | Condition::OnBattlefield(_)
        | Condition::StrictlyGreatestPower(_)
        | Condition::Cast(_)
        | Condition::CastFrom(..)
        | Condition::EnteredOrCastFromYour(_)
        | Condition::ChoseOtherRingBearer
        | Condition::IsExtraTurn
        | Condition::YouDiscarded(_)
        | Condition::Monstrous(_)
        | Condition::AttackingBattle(_)
        | Condition::AttackingAlone(_)
        | Condition::AttackedOrBlockedThisCombat(_)
        | Condition::AttackedAlongside(..)
        | Condition::AttackedBattleThisTurn(_)
        | Condition::DealtCombatDamageToCreatureThisTurn(_)
        | Condition::DamagedAnotherCreatureThisTurn(_)
        | Condition::ColoredManaSymbolsAtLeast(..)
        | Condition::HasSingleTarget(_)
        | Condition::Renowned(_)
        | Condition::Paired(_)
        | Condition::PairedWithSoulbond(_)
        | Condition::WasControlledBy(..)
        | Condition::AnyWasControlledBy(..)
        | Condition::ExiledMatching(_)
        | Condition::HasChosenName(_)
        | Condition::DrewInDrawStep(_)
        | Condition::HadNoCardsInHandAtTurnStart(_)
        | Condition::PlayerCastSameNameThisTurn(..)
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
        | Condition::During { .. }
        | Condition::MeldPair(_)
        | Condition::EnteredThisTurnUnder { .. }
        | Condition::EnteredLastTurnUnder { .. }
        | Condition::SacrificedThisTurn(..)
        | Condition::DealtExcessDamage(_)
        | Condition::ActivatedAtLeastThisTurn(_)
        | Condition::CycledThisNameAtLeast(_)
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

/// Whether `condition` compares an amount, as a static ability's condition reads it
/// ([`counted`]), that `read` accepts.
#[allow(clippy::too_many_lines, reason = "one arm per condition")]
fn compares(condition: &Condition, read: &dyn Fn(&Counted) -> bool) -> bool {
    let mentions = |amount: &Amount| reads_amount(amount, read);
    match condition {
        Condition::Compare(left, _, right) => mentions(left) || mentions(right),
        Condition::Not(condition) => compares(condition, read),
        Condition::All(conditions) | Condition::Any(conditions) => {
            conditions.iter().any(|condition| compares(condition, read))
        }
        Condition::AbilityNotUsedThisTurn
        | Condition::EchoDue
        | Condition::PlayedLandThisTurn
        | Condition::CameUnderControlThisTurn
        | Condition::HasAnotherActivatedAbility
        | Condition::TributeNotPaid
        | Condition::ItIs(_)
        | Condition::Did
        | Condition::DidEach
        | Condition::PowerBecameThisWay(_)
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
        | Condition::RemovedLoyaltyAtLeast(_)
        | Condition::ExploitedByThis
        | Condition::EnteredWithThisAbility
        | Condition::Is(..)
        | Condition::CardIs(..)
        | Condition::EnteredThisTurn(_)
        | Condition::FirstTimeTappedThisTurn(_)
        | Condition::FirstCountersThisTurn(_)
        | Condition::FirstCountersOfKindThisTurn(..)
        | Condition::ReceivedCounterThisTurn(_)
        | Condition::PutCounterThisTurn(..)
        | Condition::OnBattlefield(_)
        | Condition::StrictlyGreatestPower(_)
        | Condition::Cast(_)
        | Condition::CastFrom(..)
        | Condition::EnteredOrCastFromYour(_)
        | Condition::ChoseOtherRingBearer
        | Condition::IsExtraTurn
        | Condition::YouDiscarded(_)
        | Condition::Monstrous(_)
        | Condition::AttackingBattle(_)
        | Condition::AttackingAlone(_)
        | Condition::AttackedOrBlockedThisCombat(_)
        | Condition::AttackedAlongside(..)
        | Condition::AttackedBattleThisTurn(_)
        | Condition::DealtCombatDamageToCreatureThisTurn(_)
        | Condition::DamagedAnotherCreatureThisTurn(_)
        | Condition::ColoredManaSymbolsAtLeast(..)
        | Condition::HasSingleTarget(_)
        | Condition::Renowned(_)
        | Condition::Paired(_)
        | Condition::PairedWithSoulbond(_)
        | Condition::WasControlledBy(..)
        | Condition::AnyWasControlledBy(..)
        | Condition::ExiledMatching(_)
        | Condition::HasChosenName(_)
        | Condition::BeenAttackedThisStep(_)
        | Condition::AttackedYouLastTurn(_)
        | Condition::AttackedYouThisCombat(_)
        | Condition::HigherLifeThanAnotherOpponent(_)
        | Condition::AttackedPlayerThisTurn { .. }
        | Condition::During { .. }
        | Condition::MeldPair(_)
        | Condition::Token(_)
        | Condition::WonFlip
        | Condition::WonClash
        | Condition::RolledAtLeast(_)
        | Condition::WasCastWith(..)
        | Condition::DrewInDrawStep(_)
        | Condition::HadNoCardsInHandAtTurnStart(_)
        | Condition::PlayerCastSameNameThisTurn(..)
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
        | Condition::CastAnotherOfThisName
        | Condition::CastAnother(_)
        | Condition::CrewedThisTurnBy(_)
        | Condition::ShareNameAtLeast { .. }
        | Condition::ShareCardType(_)
        | Condition::AllShareCardType(_)
        | Condition::ShareColor(_)
        | Condition::SameColors(_)
        | Condition::FirstCastThisTurn { .. }
        | Condition::AsCast(_) => false,
    }
}

/// Whether `amount` is one that `read` accepts, or a number more than one.
fn reads_amount(amount: &Amount, read: &dyn Fn(&Counted) -> bool) -> bool {
    counted(amount).is_some_and(|n| {
        read(&n) || matches!(n, Counted::Plus(_, amount) if reads_amount(amount, read))
    })
}

/// What `condition`, an "as long as" or a state trigger's condition, reads that no layer writes.
pub(super) fn inputs_read(condition: &Condition) -> Inputs {
    let compared = |read: fn(&Counted) -> bool| compares(condition, &read);
    [
        (
            compared(|n| matches!(n, Counted::Counters(_) | Counted::AllCounters)),
            Inputs::COUNTERS,
        ),
        (
            compared(|n| matches!(n, Counted::Life | Counted::LowestOpposingLife)),
            Inputs::LIFE,
        ),
        (
            compared(|n| {
                matches!(
                    n,
                    Counted::PlayerCounters(_) | Counted::MostOpposingCounters(_)
                )
            }),
            Inputs::PLAYER_COUNTERS,
        ),
        (
            compared(|n| matches!(n, Counted::UnspentMana(_))),
            Inputs::UNSPENT_MANA,
        ),
        (
            compared(|n| {
                matches!(
                    n,
                    Counted::Hand | Counted::FewestOpposingHand | Counted::MostOpposingHand
                )
            }),
            Inputs::HAND,
        ),
        (
            compared(|n| matches!(n, Counted::Library | Counted::SmallestLibrary))
                || condition.any(&|c| asked_of_top(c).is_some()),
            Inputs::LIBRARY,
        ),
        (
            compared(|n| matches!(n, Counted::ExiledWithThisTypes | Counted::ExiledWithThis(_))),
            Inputs::LINKED,
        ),
        (
            compared(|n| {
                matches!(
                    n,
                    Counted::GraveyardCards(..)
                        | Counted::MostOpposingGraveyard(_)
                        | Counted::GraveyardTypes(_)
                        | Counted::GraveyardManaValues(_)
                )
            }),
            Inputs::GRAVEYARDS,
        ),
        (
            compared(|n| matches!(n, Counted::ExiledCards | Counted::OwnedInExile(..))),
            Inputs::EXILE,
        ),
        (reads_filter(condition, mentions_tapped), Inputs::TAPPED),
        (
            reads_filter(condition, mentions_counter),
            Inputs::ANY_COUNTERS,
        ),
        (
            asks_turn(condition) || reads_filter(condition, mentions_entered),
            Inputs::TURN,
        ),
        (asks_step(condition), Inputs::STEP),
        (
            compared(|n| {
                matches!(
                    n,
                    Counted::CounterKinds(_) | Counted::CountersOn(..) | Counted::CountersAmong(_)
                )
            }),
            Inputs::ANY_COUNTERS,
        ),
        (
            reads_filter(condition, mentions_attacking)
                || condition.any(&|c| matches!(c, Condition::AttackingAlone(_))),
            Inputs::ATTACKERS,
        ),
        (reads_filter(condition, mentions_block), Inputs::BLOCKS),
    ]
    .into_iter()
    .filter(|&(reads, _)| reads)
    .fold(Inputs::NONE, |inputs, (_, input)| inputs.union(input))
}

/// Whether a static ability's "as long as" reads the number of `kind` counters on the
/// permanent with the ability, alone or among those of every kind, so that a change in it may change whether the ability
/// applies.
pub fn reads_counters(condition: &Condition, kind: CounterKind) -> bool {
    compares(condition, &|n| {
        matches!(n, Counted::AllCounters) || matches!(n, Counted::Counters(k) if *k == kind)
    })
}

/// Whether [`holds`] reads `condition`.
#[allow(clippy::too_many_lines, reason = "one arm per condition")]
pub(crate) fn supported(condition: &Condition) -> bool {
    match condition {
        Condition::Paid(_)
        | Condition::OnBattlefield(Objects::This)
        | Condition::Monstrous(Objects::This)
        | Condition::Cast(Objects::This)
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
            | vellum_card::PlayerDesignation::EnduringStory,
        )
        // "As long as you've completed a dungeon": completing one marks the results stale.
        | Condition::CompletedDungeon(Players::You)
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
        | Condition::PlayedLandThisTurn
        | Condition::CameUnderControlThisTurn
        | Condition::HasAnotherActivatedAbility
        | Condition::TributeNotPaid
        | Condition::ItIs(_)
        | Condition::Did
        | Condition::DidEach
        | Condition::PowerBecameThisWay(_)
        | Condition::DealtDamageToPlayer
        | Condition::WonFlip
        | Condition::WonClash
        | Condition::RolledAtLeast(_)
        | Condition::WasCastWith(..)
        | Condition::Is(..)
        | Condition::EnteredThisTurn(_)
        | Condition::FirstTimeTappedThisTurn(_)
        | Condition::FirstCountersThisTurn(_)
        | Condition::FirstCountersOfKindThisTurn(..)
        | Condition::ReceivedCounterThisTurn(_)
        | Condition::PutCounterThisTurn(..)
        | Condition::OnBattlefield(_)
        | Condition::StrictlyGreatestPower(_)
        | Condition::Cast(_)
        | Condition::CastFrom(..)
        | Condition::EnteredOrCastFromYour(_)
        | Condition::ChoseOtherRingBearer
        | Condition::EnteredLastTurnUnder { .. }
        | Condition::YouDiscarded(_)
        | Condition::Monstrous(_)
        | Condition::AttackingBattle(_)
        | Condition::AttackingAlone(_)
        | Condition::AttackedOrBlockedThisCombat(_)
        | Condition::AttackedAlongside(..)
        | Condition::AttackedBattleThisTurn(_)
        | Condition::DealtCombatDamageToCreatureThisTurn(_)
        | Condition::DamagedAnotherCreatureThisTurn(_)
        | Condition::ColoredManaSymbolsAtLeast(..)
        | Condition::HasSingleTarget(_)
        | Condition::Renowned(_)
        | Condition::Paired(_)
        | Condition::PairedWithSoulbond(_)
        | Condition::WasControlledBy(..)
        | Condition::AnyWasControlledBy(..) | Condition::ExiledMatching(_)
        | Condition::SpentMana(_)
        | Condition::ActivationSpentFrom(_)
        | Condition::SpentSnowMana
        | Condition::SpentSnowManaOfSpellsColor
        | Condition::UnattachedFrom(_)
        | Condition::ReturnedLandHadNonbasicType
        | Condition::ActivationCostHasX
        | Condition::ActivationCostHasTap
        | Condition::RemovedLoyaltyAtLeast(_)
        | Condition::ExploitedByThis
        | Condition::EnteredWithThisAbility
        | Condition::HasChosenName(_)
        | Condition::DrewInDrawStep(_)
        | Condition::HadNoCardsInHandAtTurnStart(_)
        | Condition::PlayerCastSameNameThisTurn(..)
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
        | Condition::MeldPair(_)
        | Condition::SacrificedThisTurn(..)
        | Condition::DealtExcessDamage(_)
        | Condition::ActivatedAtLeastThisTurn(_)
        | Condition::CycledThisNameAtLeast(_)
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

/// What `amount` is for the permanent at battlefield position `at`, as [`holds`] compares it.
///
/// # Panics
///
/// As [`holds`] does.
#[inline]
fn read_amount<L: Layout>(
    s: &State<L>,
    at: usize,
    amount: &Amount,
    results: &impl LayerResults,
) -> i64 {
    use crate::layout::Number as _;
    let wide = |count: usize| i64::try_from(count).unwrap_or(i64::MAX);
    match counted(amount) {
        None if let Some(filter) = different_powers(amount) => {
            wide(results.different_powers(filter))
        }
        Some(Counted::Number(n)) => i64::from(n),
        Some(Counted::Counters(kind)) => s.counters_of(s.battlefield()[at], kind).to_i64(),
        // See CR 122.1: "A counter is a marker placed on an object or player", so one of any kind
        // counts.
        Some(Counted::AllCounters) => s.counters(s.battlefield()[at]).total().to_i64(),
        Some(Counted::Hand) => i64::from(results.own_hand()),
        Some(Counted::FewestOpposingHand) => (s.opponents_of(results.you()).in_seat_order())
            .map(|p| i64::from(s.hand_size(p)))
            .min()
            .unwrap_or(i64::MAX),
        Some(Counted::MostOpposingHand) => (s.opponents_of(results.you()).in_seat_order())
            .map(|p| i64::from(s.hand_size(p)))
            .max()
            .unwrap_or(0),
        // A library both players share is each player's.
        Some(Counted::Library) => wide(s.library(results.you()).len()),
        Some(Counted::SmallestLibrary) => wide(counted::smallest_library(s)),
        Some(Counted::GraveyardCards(scope, filter)) => {
            wide(results.graveyard_cards(scope, filter))
        }
        Some(Counted::MostOpposingGraveyard(filter)) => {
            wide(results.most_opposing_graveyard_cards(filter))
        }
        Some(Counted::GraveyardTypes(scope)) => {
            i64::try_from(results.graveyard_types(scope)).expect("card types fit in i64")
        }
        Some(Counted::GraveyardManaValues(scope)) => wide(results.graveyard_mana_values(scope)),
        Some(Counted::ExiledWithThisTypes) => i64::from(results.exiled_card_types()),
        Some(Counted::ExiledWithThis(cards)) => i64::from(results.exiled_with_count(cards)),
        Some(Counted::ExiledCards) => wide(s.cards_in_exile()),
        Some(Counted::OwnedInExile(of, quality)) => wide(results.exiled_cards(of, quality)),
        Some(Counted::Permanents(filter)) => wide(results.count(filter)),
        Some(Counted::Others(filter)) => wide(results.count_others(filter)),
        Some(Counted::ControlledBy(whose, filter)) => {
            wide(results.count_controlled_by(whose, filter))
        }
        Some(Counted::Life) => s.player(results.you()).life().to_i64(),
        // See CR 103.4: "Each player begins the game with a starting life total of 20.", or of
        // 40 in a Commander game.
        Some(Counted::StartingLife) => results.starting_life(),
        Some(Counted::Plus(more, amount)) => {
            i64::from(more).saturating_add(read_amount_cold(s, at, amount, results))
        }
        Some(Counted::LowestOpposingLife) => (s.opponents_of(results.you()).in_seat_order())
            .map(|p| s.player(p).life().to_i64())
            .min()
            .unwrap_or(0),
        Some(Counted::PlayerCounters(kind)) => player_counters(s, results.you(), kind),
        // Of several opponents, one alone must have that many.
        Some(Counted::MostOpposingCounters(kind)) => {
            (s.opponents_of(results.you()).in_seat_order())
                .map(|p| player_counters(s, p, kind))
                .max()
                .unwrap_or(0)
        }
        // See CR 106.4: "it can stay in the player's mana pool as unspent mana."
        Some(Counted::UnspentMana(players)) => {
            each_total(s, players, results, Player::unspent_mana)
        }
        Some(Counted::Devotion(colors)) => i64::from(results.devotion(colors)),
        Some(Counted::Tally(players, tally)) => results.tally(players, tally),
        Some(Counted::CounterKinds(filter)) => wide(results.counter_kinds(filter)),
        Some(Counted::CountersOn(filter, kind)) => wide(results.counters_on(filter, kind)),
        Some(Counted::CountersAmong(filter)) => wide(results.counters_among(filter)),
        Some(Counted::UnlockedDoors(filter)) => wide(results.unlocked_doors(filter)),
        Some(Counted::CompletedDungeons) => {
            i64::from(s.dungeon_place(results.you()).completed_distinct())
        }
        Some(Counted::Devoured) => s.devoured_of(s.battlefield()[at]).to_i64(),
        None => unreachable!("the card table refuses a static ability that compares this"),
    }
}

/// [`read_amount`] out of line, for the amount inside a sum, so that the compiler can still
/// inline the common case.
#[cold]
#[inline(never)]
fn read_amount_cold<L: Layout>(
    s: &State<L>,
    at: usize,
    amount: &Amount,
    results: &impl LayerResults,
) -> i64 {
    read_amount(s, at, amount, results)
}

/// Whether a static ability's "as long as" holds for the permanent at battlefield position
/// `at`. The state gives the base values. The layer results so far determine which
/// permanents pass a filter and how many do.
///
/// # Panics
///
/// If the condition needs a permanent and `at` is outside the battlefield list, or if
/// [`applied`](super::applied) refuses the condition.
#[allow(clippy::too_many_lines)] // One arm per condition a static ability may ask.
pub fn holds<L: Layout>(
    s: &State<L>,
    at: usize,
    condition: &Condition,
    results: &impl LayerResults,
) -> bool {
    let amount = |amount: &Amount| read_amount(s, at, amount, results);
    match condition {
        // See CR 702.33d: a permanent remembers each kind of cost its spell paid.
        Condition::Paid(kind) => s.paid(s.battlefield()[at], *kind),
        // See CR 701.37b: a permanent stays monstrous until it leaves the battlefield.
        Condition::Monstrous(Objects::This) => s.is_monstrous(s.battlefield()[at]),
        // Whatever became of the battle since (see CR 508.1b): it attacked it when it attacked.
        Condition::AttackedBattleThisTurn(Objects::This) => {
            s.attacked_battle_this_turn(s.battlefield()[at])
        }
        Condition::Cast(Objects::This) => s.was_cast(s.battlefield()[at]),
        Condition::AttackingAlone(Objects::This) => s.is_attacking_alone(s.battlefield()[at]),
        // See CR 702.112b: "Once a permanent becomes renowned, it stays renowned until it
        // leaves the battlefield."
        Condition::Renowned(Objects::This) => {
            (s.marks(s.battlefield()[at])).contains(crate::memos::ObjectMarks::RENOWNED)
        }
        // See CR 702.95e: paired while both are creatures one player controls, read from the
        // layer results so far, which the layers fill in place.
        Condition::Paired(Objects::This) => s.paired_with(s.battlefield()[at]).is_some(),
        // Whoever has gained control of it since, it entered when it entered.
        Condition::EnteredThisTurn(Objects::This) => s.tracked(
            crate::trackers::Tracker::EnteredThisTurn,
            s.battlefield()[at],
        ),
        Condition::Compare(
            Amount::Count(Objects::All {
                zone: Zone::Battlefield,
                filter,
            }),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ) => results.any(*filter),
        // "As long as you've committed a crime this turn", read of the controller after
        // layer 2.
        Condition::Compare(..)
            if let Some((players, tally, happened)) = flag_compared(condition) =>
        {
            results.tally_happened(players, tally) == happened
        }
        Condition::Compare(Amount::Counters(Objects::This, kind), cmp, Amount::Fixed(n)) => {
            use crate::layout::Number as _;
            let count = s.counters_of(s.battlefield()[at], *kind).to_i64();
            cmp.holds_wide(count, i64::from(*n))
        }
        Condition::Compare(left, comparison, right) => {
            comparison.holds_wide(amount(left), amount(right))
        }
        Condition::Is(Objects::This, filter) => results.is(*filter),
        Condition::Is(Objects::AttachedTo, Filter::Attacking) => {
            (s.object(s.battlefield()[at]).attached_to())
                .is_some_and(|host| s.object(host).is_attacking())
        }
        Condition::Is(Objects::AttachedTo, filter) => results.host_is(*filter),
        Condition::Holds(
            Players::You,
            designation @ (vellum_card::PlayerDesignation::CitysBlessing
            | vellum_card::PlayerDesignation::EnduringStory),
        ) => s.holds_designation(results.you(), *designation),
        // See CR 309.7: whichever dungeon it was, and however long ago.
        Condition::CompletedDungeon(Players::You) => s.dungeon_place(results.you()).completed() > 0,
        // The layers ask this only of an object at a battlefield position.
        Condition::OnBattlefield(Objects::This) => true,
        Condition::Not(condition) => !holds(s, at, condition, results),
        Condition::All(conditions) => conditions.iter().all(|c| holds(s, at, c, results)),
        Condition::Any(conditions) => conditions.iter().any(|c| holds(s, at, c, results)),
        Condition::TurnOf(players) => is_turn_of(s, *players, results),
        Condition::IsExtraTurn => s.turn().is_extra_turn(),
        Condition::CastSpellThisTurn(players, filter) => results.cast_spell_kind(*players, filter),
        Condition::AttackedWithAtLeast(players, filter, n) => {
            results.attacked_with_at_least(*players, filter, *n)
        }
        Condition::PutCounterOnThisTurn(players, filter) => {
            results.put_counter_on_kind(*players, filter)
        }
        Condition::EnteredThisTurnUnder {
            players,
            filter,
            another,
        } => results.entered_under(*players, filter, *another),
        Condition::During { turn, point } => during(s, *turn, *point, results),
        Condition::CardIs(..) if let Some(filter) = asked_of_top(condition) => {
            results.library_top_is(filter)
        }
        Condition::AbilityNotUsedThisTurn
        | Condition::EchoDue
        | Condition::PlayedLandThisTurn
        | Condition::CameUnderControlThisTurn
        | Condition::HasAnotherActivatedAbility
        | Condition::TributeNotPaid
        | Condition::ItIs(_)
        | Condition::Did
        | Condition::DidEach
        | Condition::PowerBecameThisWay(_)
        | Condition::DealtDamageToPlayer
        | Condition::WonFlip
        | Condition::WonClash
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
        | Condition::OnBattlefield(_)
        | Condition::StrictlyGreatestPower(_)
        | Condition::Cast(_)
        | Condition::CastFrom(..)
        | Condition::EnteredOrCastFromYour(_)
        | Condition::ChoseOtherRingBearer
        | Condition::EnteredLastTurnUnder { .. }
        | Condition::YouDiscarded(_)
        | Condition::Monstrous(_)
        | Condition::AttackingBattle(_)
        | Condition::AttackingAlone(_)
        | Condition::AttackedOrBlockedThisCombat(_)
        | Condition::AttackedAlongside(..)
        | Condition::AttackedBattleThisTurn(_)
        | Condition::DealtCombatDamageToCreatureThisTurn(_)
        | Condition::DamagedAnotherCreatureThisTurn(_)
        | Condition::ColoredManaSymbolsAtLeast(..)
        | Condition::HasSingleTarget(_)
        | Condition::Renowned(_)
        | Condition::Paired(_)
        | Condition::PairedWithSoulbond(_)
        | Condition::WasControlledBy(..)
        | Condition::AnyWasControlledBy(..)
        | Condition::ExiledMatching(_)
        | Condition::SpentMana(_)
        | Condition::ActivationSpentFrom(_)
        | Condition::SpentSnowMana
        | Condition::SpentSnowManaOfSpellsColor
        | Condition::UnattachedFrom(_)
        | Condition::ReturnedLandHadNonbasicType
        | Condition::ActivationCostHasX
        | Condition::ActivationCostHasTap
        | Condition::RemovedLoyaltyAtLeast(_)
        | Condition::ExploitedByThis
        | Condition::EnteredWithThisAbility
        | Condition::HasChosenName(_)
        | Condition::DrewInDrawStep(_)
        | Condition::HadNoCardsInHandAtTurnStart(_)
        | Condition::PlayerCastSameNameThisTurn(..)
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
        | Condition::MeldPair(_)
        | Condition::SacrificedThisTurn(..)
        | Condition::DealtExcessDamage(_)
        | Condition::ActivatedAtLeastThisTurn(_)
        | Condition::CycledThisNameAtLeast(_)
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
        | Condition::Token(_) => {
            unreachable!("the card table refuses a static ability with this condition")
        }
    }
}
