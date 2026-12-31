//! Conditions, and the amounts they compare, that are read without an interpreter scene, and an
//! amount read for an object as it was.
//!
//! Implements: none. Reads printed numbers, a player's own zone sizes and a spell's X.

use vellum_card::{Amount, Castings, Condition, Objects, PaidAmount, Players, Zone};
use vellum_kernel::memos::ObjectMarks;

use crate::filter::Filter;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{ObjectRef, State, Tracker, ZoneKey};
use crate::table::GameTable;

/// [`super::amount_for`] for `source` as the object it was, though it may have left since: what is linked
/// to it is still read (see CR 607.2a).
pub(crate) fn amount_of_source<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    source: ObjectRef<L>,
    player: Seat,
    amount: Amount,
) -> Result<u32, Full> {
    let mut subject = super::of_player(s, t, source.slot, player);
    subject.of.source = Some(source);
    super::without_resolution(s, t, &subject, None, |scene| scene.count_amount(amount))
}

/// [`super::amount_for`] for a spell being cast whose announced X is `x` and whose chosen casting
/// options are `costs`, which no stack entry has been read for yet: "twice X damage" divided as
/// the targets are chosen.
#[cold]
#[inline(never)]
pub(crate) fn amount_for_x<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    player: Seat,
    costs: Option<Castings>,
    amount: Amount,
    x: L::Count,
) -> Result<u32, Full> {
    amount_for_entry(s, t, slot, player, costs, amount, x, None)
}

/// [`amount_for_x`] with `paid`, the object already chosen for the cost on the stack entry
/// (such as an Equipment chosen for [`vellum_card::CostPart::UnattachFromSource`]).
#[cold]
#[inline(never)]
#[allow(clippy::too_many_arguments)]
pub(crate) fn amount_for_entry<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    player: Seat,
    costs: Option<Castings>,
    amount: Amount,
    x: L::Count,
    paid: Option<ObjectRef<L>>,
) -> Result<u32, Full> {
    let mut subject = super::of_player(s, t, slot, player);
    subject.info.object = paid;
    let registers = super::scene::Registers {
        paid_x: Some(x),
        ..super::scene::Registers::default()
    };
    let words = subject.words.unwrap_or(crate::state::READ_NOW);
    super::scene::Scene {
        s,
        t,
        subject: &subject,
        costs,
        x,
        targets: &[],
        registers: &registers,
        words,
        direct_words: None,
    }
    .count_amount(amount)
}

/// The value of `amount` for the player `you`, where it is a printed number, the number of cards
/// in a zone of their own, or the X announced for the spell in `slot` while it is on the stack
/// (see CR 107.3a); none for any other. Counts have the same width as in
/// `Scene::value`.
#[inline]
#[allow(clippy::too_many_lines, reason = "one arm per amount")]
fn own_amount<L: Layout>(s: &State<L>, slot: L::Slot, you: Seat, amount: Amount) -> Option<i64> {
    match amount {
        Amount::Fixed(n) => Some(i64::from(n)),
        // "If X is 5 or more, this spell can't be countered": the X of a spell on the stack.
        Amount::X => (s.spell(s.object_ref(slot)))
            .and_then(|spell| s.spell_entry(spell))
            .map(|entry| vellum_kernel::Number::to_i64(entry.x)),
        Amount::Count(&Objects::All {
            zone: zone @ (Zone::Library | Zone::Hand | Zone::Graveyard),
            filter: Filter::Whose(&Players::You),
        }) => {
            let cards = s.only_cards(s.zone(ZoneKey::Of(you, zone)));
            Some(vellum_kernel::Number::to_i64(s.count_objects(cards)))
        }
        Amount::ThatMany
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
        | Amount::Count(_)
        | Amount::Times(..)
        | Amount::DividedBy { .. }
        | Amount::Half { .. }
        | Amount::Fraction { .. }
        | Amount::Plus(..)
        | Amount::Difference(..)
        | Amount::AbsoluteDifference(..)
        | Amount::Sum(..)
        | Amount::Quotient(..)
        | Amount::Power(_)
        | Amount::Toughness(_)
        | Amount::Devoured(_)
        | Amount::DevouredMatching(..)
        | Amount::TimesMutated(_)
        | Amount::CastsOfCommander(_)
        | Amount::Divided { .. }
        | Amount::DividedEvenly { .. }
        | Amount::PlayersAttacked
        | Amount::UnspentMana(_)
        | Amount::UnspentManaOf(..)
        | Amount::ExcessDamage(_)
        | Amount::GreatestSharingCreatureType(_)
        | Amount::AbilitiesAmong(..)
        | Amount::UnlockedDoors(_)
        | Amount::ManaValue(_)
        | Amount::TotalToxic(_)
        | Amount::ColorsOf(_)
        | Amount::ChosenColorsOf(_)
        | Amount::CreatureTypesOf(_)
        | Amount::NotedTypes(_)
        | Amount::NameStickers { .. }
        | Amount::TypeWordCount(_)
        | Amount::GenericInCost(_)
        | Amount::AtMost(..)
        | Amount::Counters(..)
        | Amount::AllCounters(_)
        | Amount::MatchingManaValues(_)
        | Amount::AllPlayerCounters(_)
        | Amount::BasePower(_)
        | Amount::OfEach(_)
        | Amount::PlayerCounters(..)
        | Amount::Life(_)
        | Amount::Most(..)
        | Amount::Fewest(..)
        | Amount::PlayersWithMore(..)
        | Amount::PlayersWithAtLeastMore(..)
        | Amount::PlayersWho(..)
        | Amount::Devotion { .. }
        | Amount::ManaSymbols { .. }
        | Amount::If { .. }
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
        | Amount::DamageBySourceThisTurn(_)
        | Amount::AttacksThisTurn(_)
        | Amount::GreatestExiledThisTurn(_)
        | Amount::LargestStoredResultGroup(_)
        | Amount::DamageDealtByThisToPlayerThisTurn(_)
        | Amount::AsCast(_)
        | Amount::DieResult
        | Amount::AttachedToRecipient(_)
        | Amount::WereAttached(_)
        | Amount::WerePermanents(_)
        | Amount::BushidoPoints(_)
        | Amount::Greatest(..)
        | Amount::Least(..)
        | Amount::Distinct(..)
        | Amount::Party(_) => None,
    }
}

/// Whether `condition` holds for the permanent in `slot` as "this" and its controller as
/// "you", where that can be read of the permanent and its controller's own zones: what a
/// scene would answer ([`super::Scene::holds`]), with none made. None for any other condition. A
/// static ability's condition is read at every check of what it does, and most are these.
#[inline]
#[allow(clippy::too_many_lines, reason = "one arm per condition")]
pub(crate) fn without_a_scene<L: Layout>(
    s: &State<L>,
    slot: L::Slot,
    condition: &Condition,
) -> Option<bool> {
    match *condition {
        Condition::EnteredThisTurn(Objects::This) => {
            Some(s.tracked(Tracker::EnteredThisTurn, slot))
        }
        Condition::Is(Objects::This, Filter::Tapped) => Some(s.object(slot).is_tapped()),
        // "As long as equipped creature is attacking".
        Condition::Is(Objects::AttachedTo, Filter::Attacking) => {
            Some((s.object(slot).attached_to()).is_some_and(|host| s.object(host).is_attacking()))
        }
        Condition::Monstrous(Objects::This) => Some(s.is_monstrous(slot)),
        Condition::AttackedOrBlockedThisCombat(Objects::This) => Some(s.declared_this_combat(slot)),
        Condition::AttackedBattleThisTurn(Objects::This) => Some(s.attacked_battle_this_turn(slot)),
        Condition::Renowned(Objects::This) => Some(s.marks(slot).contains(ObjectMarks::RENOWNED)),
        Condition::IsExtraTurn => Some(s.turn().is_extra_turn()),
        Condition::PlayedLandThisTurn => Some(s.player(s.controller(slot)).lands_played() > 0),
        Condition::EchoDue => Some(s.marks(slot).contains(ObjectMarks::ECHO_DUE)),
        Condition::CameUnderControlThisTurn => Some(s.came_under_control_this_turn(slot)),
        Condition::ControlledSinceYourTurnBegan => {
            let object = s.object(slot);
            Some(object.on_battlefield() && !object.is_summoning_sick())
        }
        Condition::TributeNotPaid => Some(!s.tribute_paid(slot)),
        Condition::Is(Objects::This, Filter::Not(&Filter::Tapped)) => {
            Some(!s.object(slot).is_tapped())
        }
        Condition::Compare(left, comparison, right) => {
            let you = s.controller(slot);
            let (left, right) = (
                own_amount(s, slot, you, left)?,
                own_amount(s, slot, you, right)?,
            );
            Some(comparison.holds_wide(left, right))
        }
        Condition::Did
        | Condition::DidEach
        | Condition::SharesProducedColor(_)
        | Condition::PowerBecameThisWay(_)
        | Condition::SearchedLibraryThisWay
        | Condition::DealtDamageToPlayer
        | Condition::AbilityNotUsedThisTurn
        | Condition::HasAnotherActivatedAbility
        | Condition::ItIs(_)
        | Condition::GuessedInDraft(_)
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
        | Condition::Is(..)
        | Condition::CardIs(..)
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
        | Condition::Token(_)
        | Condition::Cast(_)
        | Condition::CastFrom(..)
        | Condition::EnteredOrCastFromYour(_)
        | Condition::EnteredUncast
        | Condition::ChoseOtherRingBearer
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
        | Condition::PlacedSticker(_)
        | Condition::RolledAtLeast(_)
        | Condition::DrewInDrawStep(_)
        | Condition::HadNoCardsInHandAtTurnStart(_)
        | Condition::BeganAsMonarch(_)
        | Condition::PlayerCastSameNameThisTurn(..)
        | Condition::DamageHistory(_)
        | Condition::BentAll(_)
        | Condition::FaceDownPlay(_)
        | Condition::TurnOf(_)
        | Condition::BeenAttackedThisStep(_)
        | Condition::DeclareAttackersWithMultipleDefenders
        | Condition::AttackedYouLastTurn(_)
        | Condition::AttackedYouThisCombat(_)
        | Condition::HigherLifeThanAnotherOpponent(_)
        | Condition::DefenderAtMaxOpponentLife
        | Condition::AttackedPlayerThisTurn { .. }
        | Condition::AttackedPlayerThisTurnWith { .. }
        | Condition::During { .. }
        | Condition::FirstOfTurn(_)
        | Condition::StartingPlayer(_)
        | Condition::StartingDeckAtLeast(_)
        | Condition::CardsAboveInGraveyard(..)
        | Condition::CardDirectlyAboveInGraveyard(..)
        | Condition::IsPlayer(..)
        | Condition::Holds(..)
        | Condition::AttackingDesignation(_)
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
        | Condition::MeldPair(_)
        | Condition::Not(_)
        | Condition::All(_)
        | Condition::Any(_)
        | Condition::WasBlockingAtDeath => None,
    }
}
