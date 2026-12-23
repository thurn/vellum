//! Which conditions static abilities can use, what they read, and how to evaluate them.
//! State triggers use the same dependency tracking when the layers watch their conditions.
//!
//! Implements: none. Validates and reads static ability and state trigger conditions.

use vellum_card::{
    Amount, Colors, Comparison, Condition, CounterKind, Filter, Objects, Players, Span, Tally,
    TriggerEvent, Zone,
};

use crate::layout::Layout;
use crate::player::Player;
use crate::player_set::PlayerSet;
use crate::state::State;

use super::mentions::{mentions_counter, mentions_tapped};
use super::{GraveyardScope, Inputs, LayerResults, read_by_the_layers, reads_printed};

/// The condition of `ability`'s trigger, if it is a state trigger (see CR 603.8).
pub fn state_condition(ability: &vellum_card::Ability) -> Option<&'static Condition> {
    let TriggerEvent::State(condition) = ability.trigger()?.event else {
        return None;
    };
    Some(condition)
}

/// Whether a change in whether `condition` holds always marks the layer results stale, so
/// that a state trigger with it needs to be matched only after they were stored
/// (`vellum_rules`' `match_states`): a comparison of amounts as a static ability's "as long
/// as" reads them (`counted`), whose inputs the layers watch ([`Inputs::of`]), or a
/// combination of such comparisons. Each variant is placed here, so a new one must be.
pub fn watched(condition: &Condition) -> bool {
    match condition {
        Condition::Compare(left, _, right) => counted(left).is_some() && counted(right).is_some(),
        Condition::Not(condition) => watched(condition),
        Condition::All(conditions) | Condition::Any(conditions) => conditions.iter().all(watched),
        Condition::Paid(_)
        | Condition::SpentMana(_)
        | Condition::AbilityNotUsedThisTurn
        | Condition::EchoDue
        | Condition::TributeNotPaid
        | Condition::ItIs(_)
        | Condition::Did
        | Condition::WonFlip
        | Condition::WonClash
        | Condition::Is(..)
        | Condition::EnteredThisTurn(_)
        | Condition::OnBattlefield(_)
        | Condition::Cast(_)
        | Condition::CastFrom(..)
        | Condition::YouDiscarded(_)
        | Condition::Monstrous(_)
        | Condition::Renowned(_)
        | Condition::Paired(_)
        | Condition::WasControlledBy(..)
        | Condition::HasChosenName(_)
        | Condition::DrewInDrawStep(_)
        | Condition::BentAll(_)
        | Condition::StartingPlayer(_)
        | Condition::TurnOf(_)
        | Condition::Holds(..)
        | Condition::RingTempted { .. }
        | Condition::TurnsBegun(..)
        | Condition::CompletedDungeon(_)
        | Condition::CompletedDungeonNamed(..)
        | Condition::CastSpellOfColor(..)
        | Condition::CastSpellThisTurn(..)
        | Condition::AttackedWith(..)
        | Condition::DealtCombatDamageBy { .. }
        | Condition::BeenAttackedThisStep(_)
        | Condition::During { .. }
        | Condition::MeldPair(_)
        | Condition::Token(_) => false,
    }
}

/// Whether `condition` asks a filter predicate of the permanent with the ability or of the
/// permanents it counts.
fn condition_reads_filter(condition: &Condition, mentions: fn(Filter) -> bool) -> bool {
    match condition {
        Condition::Is(_, filter) => mentions(*filter),
        Condition::Compare(..) => compares(
            condition,
            &|n| matches!(n, Counted::Permanents(f) | Counted::Others(f) if mentions(*f)),
        ),
        Condition::Not(condition) => condition_reads_filter(condition, mentions),
        Condition::All(conditions) | Condition::Any(conditions) => conditions
            .iter()
            .any(|condition| condition_reads_filter(condition, mentions)),
        Condition::Paid(_)
        | Condition::SpentMana(_)
        | Condition::AbilityNotUsedThisTurn
        | Condition::EchoDue
        | Condition::TributeNotPaid
        | Condition::ItIs(_)
        | Condition::Did
        | Condition::WonFlip
        | Condition::WonClash
        | Condition::EnteredThisTurn(_)
        | Condition::OnBattlefield(_)
        | Condition::Cast(_)
        | Condition::CastFrom(..)
        | Condition::YouDiscarded(_)
        | Condition::Monstrous(_)
        | Condition::Renowned(_)
        | Condition::Paired(_)
        | Condition::WasControlledBy(..)
        | Condition::HasChosenName(_)
        | Condition::DrewInDrawStep(_)
        | Condition::BentAll(_)
        | Condition::StartingPlayer(_)
        | Condition::TurnOf(_)
        | Condition::Holds(..)
        | Condition::RingTempted { .. }
        | Condition::TurnsBegun(..)
        | Condition::CompletedDungeon(_)
        | Condition::CompletedDungeonNamed(..)
        | Condition::CastSpellOfColor(..)
        | Condition::CastSpellThisTurn(..)
        | Condition::AttackedWith(..)
        | Condition::DealtCombatDamageBy { .. }
        | Condition::BeenAttackedThisStep(_)
        | Condition::During { .. }
        | Condition::MeldPair(_)
        | Condition::Token(_) => false,
    }
}

/// Whether `condition` compares an amount, as a static ability's condition reads it
/// ([`counted`]), that `read` accepts.
fn compares(condition: &Condition, read: &dyn Fn(&Counted) -> bool) -> bool {
    let mentions = |amount: &Amount| counted(amount).is_some_and(|n| read(&n));
    match condition {
        Condition::Compare(left, _, right) => mentions(left) || mentions(right),
        Condition::Not(condition) => compares(condition, read),
        Condition::All(conditions) | Condition::Any(conditions) => {
            conditions.iter().any(|condition| compares(condition, read))
        }
        Condition::AbilityNotUsedThisTurn
        | Condition::EchoDue
        | Condition::TributeNotPaid
        | Condition::ItIs(_)
        | Condition::Did
        | Condition::Paid(_)
        | Condition::SpentMana(_)
        | Condition::Is(..)
        | Condition::EnteredThisTurn(_)
        | Condition::OnBattlefield(_)
        | Condition::Cast(_)
        | Condition::CastFrom(..)
        | Condition::YouDiscarded(_)
        | Condition::Monstrous(_)
        | Condition::Renowned(_)
        | Condition::Paired(_)
        | Condition::WasControlledBy(..)
        | Condition::HasChosenName(_)
        | Condition::BeenAttackedThisStep(_)
        | Condition::During { .. }
        | Condition::MeldPair(_)
        | Condition::Token(_)
        | Condition::WonFlip
        | Condition::WonClash
        | Condition::DrewInDrawStep(_)
        | Condition::BentAll(_)
        | Condition::StartingPlayer(_)
        | Condition::TurnOf(_)
        | Condition::Holds(..)
        | Condition::RingTempted { .. }
        | Condition::TurnsBegun(..)
        | Condition::CompletedDungeon(_)
        | Condition::CompletedDungeonNamed(..)
        | Condition::CastSpellOfColor(..)
        | Condition::CastSpellThisTurn(..)
        | Condition::AttackedWith(..)
        | Condition::DealtCombatDamageBy { .. } => false,
    }
}

/// What `condition`, an "as long as" or a state trigger's condition, reads that no layer
/// writes.
pub(super) fn inputs_read(condition: &Condition) -> Inputs {
    let compared = |read: fn(&Counted) -> bool| compares(condition, &read);
    [
        (
            compared(|n| matches!(n, Counted::Counters(_))),
            Inputs::COUNTERS,
        ),
        (
            compared(|n| matches!(n, Counted::Life | Counted::LowestOpposingLife)),
            Inputs::LIFE,
        ),
        (
            compared(|n| matches!(n, Counted::UnspentMana(_))),
            Inputs::UNSPENT_MANA,
        ),
        (compared(|n| matches!(n, Counted::Hand)), Inputs::HAND),
        (
            compared(|n| matches!(n, Counted::GraveyardCards(_) | Counted::GraveyardTypes(_))),
            Inputs::GRAVEYARDS,
        ),
        (
            condition_reads_filter(condition, mentions_tapped),
            Inputs::TAPPED,
        ),
        (
            condition_reads_filter(condition, mentions_counter),
            Inputs::ANY_COUNTERS,
        ),
        (asks_turn(condition), Inputs::TURN),
    ]
    .into_iter()
    .filter(|&(reads, _)| reads)
    .fold(Inputs::NONE, |inputs, (_, input)| inputs.union(input))
}

/// Whether every permanent with the same card, ability and controller gets the same answer to
/// this state trigger's `condition`: it is [`watched`] and compares no counters, so it reads
/// only permanents through a filter, a life total or a hand size, all for the controller. Nor
/// does it count "another" permanent, which leaves out a different one for each.
pub fn shared(condition: &Condition) -> bool {
    watched(condition)
        && !compares(condition, &|n| {
            matches!(n, Counted::Counters(_) | Counted::Others(_))
        })
}

/// Whether a static ability's "as long as" reads the number of `kind` counters on the
/// permanent with the ability, so that a change in it may change whether the ability
/// applies.
pub fn reads_counters(condition: &Condition, kind: CounterKind) -> bool {
    compares(
        condition,
        &|n| matches!(n, Counted::Counters(k) if *k == kind),
    )
}

/// The players of a "during your turn" or "during an opponent's turn" that a static ability's
/// condition can say ([`Condition::TurnOf`]): you, or each opponent, of the permanent's
/// controller. `None` for any other player, which the card table refuses.
const fn turn_of(players: Players) -> Option<Players> {
    match players {
        Players::You | Players::EachOpponent => Some(players),
        Players::EachPlayer
        | Players::Target(_)
        | Players::ControllerOf(_)
        | Players::OwnerOf(_)
        | Players::Enchanted
        | Players::ThatPlayer
        | Players::DefendingPlayer
        | Players::GiftRecipient
        | Players::Chosen
        | Players::MostLife
        | Players::SubgameNonwinners
        | Players::EachOther(_) => None,
    }
}

/// Whether `condition` asks whose turn it is ([`Condition::TurnOf`]) or compares a tally of the
/// turn ([`Amount::Tally`]), which the beginning of a turn changes ([`super::Inputs::TURN`]).
/// A tally also changes during the turn, which marks the results stale while the layers read
/// one ([`crate::trackers::Tallies::in_layers`]).
fn asks_turn(condition: &Condition) -> bool {
    condition.any(&|c| {
        matches!(c, Condition::TurnOf(_))
            || matches!(
                c,
                Condition::Compare(Amount::Tally(..), _, _)
                    | Condition::Compare(_, _, Amount::Tally(..))
            )
    })
}

/// The tally a static ability's condition compares only for whether it happened this turn
/// ([`Tally::reads_flag`]), with its players and whether it asks that it happened: "as long as
/// you've committed a crime this turn". `None` for any other condition.
fn flag_compared(condition: &Condition) -> Option<(Players, Tally, bool)> {
    let Condition::Compare(Amount::Tally(players, tally, span), comparison, Amount::Fixed(n)) =
        condition
    else {
        return None;
    };
    let happened = tally.reads_flag(*span, *comparison, i64::from(*n))?;
    tally_players(*players).map(|players| (players, *tally, happened))
}

/// The players a static ability's tally may name: you, each opponent or each player, of the
/// permanent's controller.
const fn tally_players(players: Players) -> Option<Players> {
    match players {
        Players::You | Players::EachOpponent | Players::EachPlayer => Some(players),
        Players::Target(_)
        | Players::ControllerOf(_)
        | Players::OwnerOf(_)
        | Players::Enchanted
        | Players::ThatPlayer
        | Players::DefendingPlayer
        | Players::GiftRecipient
        | Players::Chosen
        | Players::MostLife
        | Players::SubgameNonwinners
        | Players::EachOther(_) => None,
    }
}

/// Whether [`holds`] reads `condition`.
pub(crate) fn supported(condition: &Condition) -> bool {
    match condition {
        Condition::Paid(_)
        | Condition::OnBattlefield(Objects::This)
        | Condition::Monstrous(Objects::This)
        | Condition::Renowned(Objects::This)
        | Condition::Paired(Objects::This)
        | Condition::Holds(Players::You, vellum_card::PlayerDesignation::CitysBlessing) => true,
        Condition::Compare(..) if flag_compared(condition).is_some() => true,
        Condition::Compare(left, _, right) => counted(left).is_some() && counted(right).is_some(),
        Condition::Is(Objects::This, filter) => read_by_the_layers(*filter),
        Condition::Not(condition) => supported(condition),
        Condition::All(conditions) | Condition::Any(conditions) => conditions.iter().all(supported),
        Condition::TurnOf(players) => turn_of(*players).is_some(),
        Condition::AbilityNotUsedThisTurn
        | Condition::EchoDue
        | Condition::TributeNotPaid
        | Condition::ItIs(_)
        | Condition::Did
        | Condition::WonFlip
        | Condition::WonClash
        | Condition::Is(..)
        | Condition::EnteredThisTurn(_)
        | Condition::OnBattlefield(_)
        | Condition::Cast(_)
        | Condition::CastFrom(..)
        | Condition::YouDiscarded(_)
        | Condition::Monstrous(_)
        | Condition::Renowned(_)
        | Condition::Paired(_)
        | Condition::WasControlledBy(..)
        | Condition::SpentMana(_)
        | Condition::HasChosenName(_)
        | Condition::DrewInDrawStep(_)
        | Condition::BentAll(_)
        | Condition::StartingPlayer(_)
        | Condition::Holds(..)
        | Condition::RingTempted { .. }
        | Condition::TurnsBegun(..)
        | Condition::CompletedDungeon(_)
        | Condition::CompletedDungeonNamed(..)
        | Condition::CastSpellOfColor(..)
        | Condition::CastSpellThisTurn(..)
        | Condition::AttackedWith(..)
        | Condition::DealtCombatDamageBy { .. }
        | Condition::BeenAttackedThisStep(_)
        | Condition::During { .. }
        | Condition::MeldPair(_)
        | Condition::Token(_) => false,
    }
}

/// Whether `condition` reads the layers' own results: whether the permanent with the ability
/// passes a filter, how many permanents do, what its controller has in hand or in their
/// graveyard, or who its controller is ("during your turn", "your life total"). Such a
/// condition is read as its effect's layer applies, after the preceding layers have settled
/// the characteristics it needs. "You" is the permanent's controller after layer 2
/// applies, so a permanent another player gained control of reads its new controller's
/// turn and life.
pub fn reads_results(condition: &Condition) -> bool {
    match condition {
        // A pair holds while both are creatures one player controls (see CR 702.95e), which
        // layers 2 and 4 settle.
        Condition::Is(..)
        | Condition::TurnOf(_)
        | Condition::Paired(_)
        | Condition::Holds(Players::You, vellum_card::PlayerDesignation::CitysBlessing) => true,
        // A tally is read of the controller after layer 2, as a life total is.
        Condition::Compare(left, _, right)
            if matches!(left, Amount::Tally(..)) || matches!(right, Amount::Tally(..)) =>
        {
            true
        }
        Condition::Compare(left, _, right) => [left, right].into_iter().any(|amount| {
            matches!(
                amount,
                Amount::Count(_)
                    | Amount::Distinct(vellum_card::Quality::CardType, _)
                    | Amount::Life(_)
                    | Amount::Fewest(..)
                    | Amount::UnspentMana(_)
                    | Amount::Devotion { .. }
            ) && matches!(
                counted(amount),
                Some(
                    Counted::Permanents(_)
                        | Counted::Others(_)
                        | Counted::Hand
                        | Counted::GraveyardCards(_)
                        | Counted::GraveyardTypes(_)
                        | Counted::Life
                        | Counted::LowestOpposingLife
                        | Counted::UnspentMana(_)
                        | Counted::Devotion(_)
                )
            )
        }),
        Condition::Not(condition) => reads_results(condition),
        Condition::All(conditions) | Condition::Any(conditions) => {
            conditions.iter().any(reads_results)
        }
        Condition::Paid(_)
        | Condition::SpentMana(_)
        | Condition::AbilityNotUsedThisTurn
        | Condition::EchoDue
        | Condition::TributeNotPaid
        | Condition::ItIs(_)
        | Condition::Did
        | Condition::WonFlip
        | Condition::WonClash
        | Condition::EnteredThisTurn(_)
        | Condition::OnBattlefield(_)
        | Condition::Cast(_)
        | Condition::CastFrom(..)
        | Condition::YouDiscarded(_)
        | Condition::Monstrous(_)
        | Condition::Renowned(_)
        | Condition::WasControlledBy(..)
        | Condition::HasChosenName(_)
        | Condition::DrewInDrawStep(_)
        | Condition::BentAll(_)
        | Condition::StartingPlayer(_)
        | Condition::Holds(..)
        | Condition::RingTempted { .. }
        | Condition::TurnsBegun(..)
        | Condition::CompletedDungeon(_)
        | Condition::CompletedDungeonNamed(..)
        | Condition::CastSpellOfColor(..)
        | Condition::CastSpellThisTurn(..)
        | Condition::AttackedWith(..)
        | Condition::DealtCombatDamageBy { .. }
        | Condition::BeenAttackedThisStep(_)
        | Condition::During { .. }
        | Condition::MeldPair(_)
        | Condition::Token(_) => false,
    }
}

/// Whether the only layer result `condition` reads is who controls each permanent: it
/// compares a devotion ([`Amount::Devotion`]) with a number. Devotion counts the mana costs of
/// the permanents a player controls, which copy effects alone change before the layers apply
/// (see CR 700.5a), so of the layers' results it reads only their controllers.
pub fn reads_only_controller(condition: &Condition) -> bool {
    let read = |amount: &Amount| {
        matches!(
            counted(amount),
            Some(Counted::Devotion(_) | Counted::Number(_))
        )
    };
    if let Condition::Compare(left, _, right) = condition {
        read(left) && read(right) && reads_results(condition)
    } else if let Condition::Not(condition) = condition {
        reads_only_controller(condition)
    } else {
        false
    }
}

/// An amount a static ability's condition may compare.
enum Counted {
    /// A number printed on the card.
    Number(u8),
    /// The counters of a kind on the permanent with the ability.
    Counters(CounterKind),
    /// The number of permanents the filter accepts, read for the controller of the
    /// permanent with the ability.
    Permanents(Filter),
    /// The number of permanents the filter accepts but the one with the ability
    /// ([`Objects::Other`]): "as long as you control another Villain".
    Others(Filter),
    /// The life total of the controller of the permanent with the ability ("you").
    Life,
    /// The lowest life total among that player's opponents: "as long as an opponent has 10 or
    /// less life". The opponents' life totals are never added together, because no card asks
    /// for their sum.
    LowestOpposingLife,
    /// The unspent mana of the controller of the permanent with the ability, or of their
    /// opponents in all.
    UnspentMana(Players),
    Hand,
    GraveyardCards(Filter),
    GraveyardTypes(GraveyardScope),
    /// The devotion to the colors of the controller of the permanent with the ability
    /// ([`Amount::Devotion`]): the mana symbols of those colors among the mana costs of the
    /// permanents they control.
    Devotion(Colors),
    /// A tally of this turn of the controller of the permanent with the ability, their
    /// opponents or every player ([`Amount::Tally`]).
    Tally(Players, Tally),
}

/// `amount` as a static ability's condition may compare it, or `None` for any other amount.
fn counted(amount: &Amount) -> Option<Counted> {
    match amount {
        Amount::Fixed(n) => Some(Counted::Number(*n)),
        Amount::Counters(Objects::This, kind) => Some(Counted::Counters(*kind)),
        Amount::Count(Objects::All {
            zone: Zone::Battlefield,
            filter,
        }) if read_by_the_layers(*filter) => Some(Counted::Permanents(*filter)),
        Amount::Count(Objects::Other(Objects::All {
            zone: Zone::Battlefield,
            filter,
        })) if read_by_the_layers(*filter) => Some(Counted::Others(*filter)),
        Amount::Count(Objects::InZoneOf {
            zone: Zone::Hand,
            players: Players::You,
            filter: Filter::Any,
        }) => Some(Counted::Hand),
        Amount::Count(Objects::InZoneOf {
            zone: Zone::Graveyard,
            players: Players::You,
            filter,
        }) if reads_printed(*filter) => Some(Counted::GraveyardCards(*filter)),
        Amount::Life(Players::You) => Some(Counted::Life),
        Amount::Fewest(Players::EachOpponent, Amount::Life(Players::You)) => {
            Some(Counted::LowestOpposingLife)
        }
        Amount::UnspentMana(players @ (Players::You | Players::EachOpponent)) => {
            Some(Counted::UnspentMana(*players))
        }
        Amount::Distinct(vellum_card::Quality::CardType, objects) => {
            GraveyardScope::of(objects).map(Counted::GraveyardTypes)
        }
        Amount::Devotion {
            players: Players::You,
            colors,
        } => Some(Counted::Devotion(*colors)),
        Amount::Tally(players, tally, Span::ThisTurn) if !tally.is_flag() => {
            tally_players(*players).map(|players| Counted::Tally(players, *tally))
        }
        Amount::X
        | Amount::ThatMany
        | Amount::Carried
        | Amount::ThoseOf(_)
        | Amount::Count(_)
        | Amount::Times(..)
        | Amount::DividedBy { .. }
        | Amount::Half { .. }
        | Amount::Plus(..)
        | Amount::Difference(..)
        | Amount::Sum(..)
        | Amount::Power(_)
        | Amount::Toughness(_)
        | Amount::Devoured(_)
        | Amount::Blockers { .. }
        | Amount::Divided { .. }
        | Amount::PlayersAttacked
        | Amount::UnspentMana(_)
        | Amount::ExcessDamage(_)
        | Amount::GreatestSharingCreatureType(_)
        | Amount::ManaValue(_)
        | Amount::ColorsOf(_)
        | Amount::CreatureTypesOf(_)
        | Amount::AtMost(..)
        | Amount::Counters(..)
        | Amount::AllCounters(_)
        | Amount::PlayerCounters(..)
        | Amount::Life(_)
        | Amount::Most(..)
        | Amount::Fewest(..)
        | Amount::PlayersWho(..)
        | Amount::Devotion { .. }
        | Amount::If { .. }
        | Amount::Speed(_)
        | Amount::StartingLife(_)
        | Amount::Tally(..)
        | Amount::TimesResolvedThisTurn
        | Amount::SpellsCastBefore
        | Amount::TimesReplicated
        | Amount::TimesKicked
        | Amount::ColorsSpent
        | Amount::ManaSpent(_)
        | Amount::Greatest(..)
        | Amount::Distinct(..)
        | Amount::Party(_) => None,
    }
}

/// The filter of "the number of different powers among [permanents]" ([`Amount::Distinct`] of powers),
/// read for the controller of the permanent with the ability, if `amount` is one the layers'
/// results can count. Power is a result of layer 7, so only a condition read after every layer
/// has applied may compare it ([`supported_after_layers`]).
fn different_powers(amount: &Amount) -> Option<Filter> {
    if let Amount::Distinct(
        vellum_card::Quality::Power,
        Objects::All {
            zone: Zone::Battlefield,
            filter,
        },
    ) = amount
        && read_by_the_layers(*filter)
    {
        Some(*filter)
    } else {
        None
    }
}

/// Whether [`holds`] reads `condition` once every layer has applied, as a static ability's
/// rule change for players is (see [CR 613.11]): "These effects are applied after all other
/// continuous effects have been applied." Besides what [`supported`] accepts, it may compare
/// the number of different powers among permanents, as coven does
/// ([`Amount::Distinct`] of powers).
///
/// [CR 613.11]: https://yawgatog.com/resources/magic-rules/#R61311
pub(crate) fn supported_after_layers(condition: &Condition) -> bool {
    let amount = |amount: &Amount| counted(amount).is_some() || different_powers(amount).is_some();
    if let Condition::Compare(left, _, right) = condition {
        amount(left) && amount(right)
    } else if let Condition::Not(condition) = condition {
        supported_after_layers(condition)
    } else if let Condition::All(conditions) | Condition::Any(conditions) = condition {
        conditions.iter().all(supported_after_layers)
    } else {
        supported(condition)
    }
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
    let wide = |count: usize| i64::try_from(count).unwrap_or(i64::MAX);
    let amount = |amount: &Amount| match counted(amount) {
        None if let Some(filter) = different_powers(amount) => {
            wide(results.different_powers(filter))
        }
        Some(Counted::Number(n)) => i64::from(n),
        Some(Counted::Counters(kind)) => {
            use crate::layout::Number as _;
            s.counters_of(s.battlefield()[at], kind).to_i64()
        }
        Some(Counted::Hand) => i64::from(results.own_hand()),
        Some(Counted::GraveyardCards(filter)) => wide(results.own_graveyard_cards(filter)),
        Some(Counted::GraveyardTypes(scope)) => {
            i64::try_from(results.graveyard_types(scope)).expect("card types fit in i64")
        }
        Some(Counted::Permanents(filter)) => wide(results.count(filter)),
        Some(Counted::Others(filter)) => wide(results.count_others(filter)),
        Some(Counted::Life) => {
            use crate::layout::Number as _;
            s.player(results.you()).life().to_i64()
        }
        Some(Counted::LowestOpposingLife) => {
            use crate::layout::Number as _;
            (s.opponents_of(results.you()).in_seat_order())
                .map(|p| s.player(p).life().to_i64())
                .min()
                .unwrap_or(0)
        }
        // See CR 106.4: "it can stay in the player's mana pool as unspent mana."
        Some(Counted::UnspentMana(players)) => {
            each_total(s, players, results, Player::unspent_mana)
        }
        Some(Counted::Devotion(colors)) => i64::from(results.devotion(colors)),
        Some(Counted::Tally(players, tally)) => results.tally(players, tally),
        None => unreachable!("the card table refuses a static ability that compares this"),
    };
    match condition {
        // See CR 702.33d: a permanent remembers each kind of cost its spell paid.
        Condition::Paid(kind) => s.paid(s.battlefield()[at], *kind),
        // See CR 701.37b: a permanent stays monstrous until it leaves the battlefield.
        Condition::Monstrous(Objects::This) => s.is_monstrous(s.battlefield()[at]),
        // See CR 702.112b: "Once a permanent becomes renowned, it stays renowned until it
        // leaves the battlefield."
        Condition::Renowned(Objects::This) => {
            (s.marks(s.battlefield()[at])).contains(crate::memos::ObjectMarks::RENOWNED)
        }
        // See CR 702.95e: paired while both are creatures one player controls, read from the
        // layer results so far, which the layers fill in place.
        Condition::Paired(Objects::This) => s.paired_with(s.battlefield()[at]).is_some(),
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
        Condition::Holds(
            Players::You,
            designation @ vellum_card::PlayerDesignation::CitysBlessing,
        ) => s.holds_designation(results.you(), *designation),
        // The layers ask this only of an object at a battlefield position.
        Condition::OnBattlefield(Objects::This) => true,
        Condition::Not(condition) => !holds(s, at, condition, results),
        Condition::All(conditions) => conditions.iter().all(|c| holds(s, at, c, results)),
        Condition::Any(conditions) => conditions.iter().any(|c| holds(s, at, c, results)),
        // See CR 102.1: "The active player is the player whose turn it is." Read of the
        // controller after layer 2, as a life total is above.
        Condition::TurnOf(players) => {
            let yours = s.turn().active() == results.you();
            yours == matches!(turn_of(*players), Some(Players::You))
        }
        Condition::AbilityNotUsedThisTurn
        | Condition::EchoDue
        | Condition::TributeNotPaid
        | Condition::ItIs(_)
        | Condition::Did
        | Condition::WonFlip
        | Condition::WonClash
        | Condition::Is(..)
        | Condition::EnteredThisTurn(_)
        | Condition::OnBattlefield(_)
        | Condition::Cast(_)
        | Condition::CastFrom(..)
        | Condition::YouDiscarded(_)
        | Condition::Monstrous(_)
        | Condition::Renowned(_)
        | Condition::Paired(_)
        | Condition::WasControlledBy(..)
        | Condition::SpentMana(_)
        | Condition::HasChosenName(_)
        | Condition::DrewInDrawStep(_)
        | Condition::BentAll(_)
        | Condition::StartingPlayer(_)
        | Condition::Holds(..)
        | Condition::RingTempted { .. }
        | Condition::TurnsBegun(..)
        | Condition::CompletedDungeon(_)
        | Condition::CompletedDungeonNamed(..)
        | Condition::CastSpellOfColor(..)
        | Condition::CastSpellThisTurn(..)
        | Condition::AttackedWith(..)
        | Condition::DealtCombatDamageBy { .. }
        | Condition::BeenAttackedThisStep(_)
        | Condition::During { .. }
        | Condition::MeldPair(_)
        | Condition::Token(_) => {
            unreachable!("the card table refuses a static ability with this condition")
        }
    }
}

/// The total of `read` over `players`, as a static ability's amount reads unspent mana (see
/// CR 106.4), from the state as the layers apply.
fn each_total<L: Layout>(
    s: &State<L>,
    players: Players,
    results: &impl LayerResults,
    read: impl Fn(&Player<L>) -> i64,
) -> i64 {
    // Read as the layer applies ([`reads_results`]), so this is the controller after
    // layer 2: a permanent another player gained control of reads that player's mana.
    let controller = results.you();
    let who = match players {
        Players::You => PlayerSet::only(controller),
        Players::EachOpponent
        | Players::EachPlayer
        | Players::Target(_)
        | Players::ControllerOf(_)
        | Players::OwnerOf(_)
        | Players::Enchanted
        | Players::ThatPlayer
        | Players::DefendingPlayer
        | Players::GiftRecipient
        | Players::Chosen
        | Players::MostLife
        | Players::SubgameNonwinners
        | Players::EachOther(_) => s.opponents_of(controller),
    };
    who.in_seat_order()
        .map(|p| read(s.player(p)))
        .fold(0i64, i64::saturating_add)
}
