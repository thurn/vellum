//! The amounts a static ability's condition may compare.
//!
//! Implements: none. Validates the amounts of static ability conditions.

use crate::query::ExiledCards;
use vellum_card::{
    Amount, Colors, Condition, CounterKind, Filter, Objects, PaidAmount, Players, Span, Tally, Zone,
};

use crate::layout::Layout;
use crate::state::State;
use crate::static_ability::{
    GraveyardScope, LifeThreshold, exiled_owned, read_by_the_layers, reads_printed,
};

/// A player, not "you", whose permanents a static ability's condition counts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NamedPlayer {
    /// The controller of what the permanent with the ability is attached to.
    HostsController,
    /// The player the permanent with the ability chose as it entered.
    Chosen,
}

/// An amount a static ability's condition may compare.
pub(super) enum Counted {
    /// A number printed on the card.
    Number(u8),
    /// The counters of a kind on the permanent with the ability.
    Counters(CounterKind),
    /// The counters of every kind together on the permanent with the ability: "as long as it has
    /// three or more counters on it".
    AllCounters,
    /// The number of permanents the filter accepts, read for the controller of the
    /// permanent with the ability.
    Permanents(Filter),
    /// The number of permanents the filter accepts but the one with the ability
    /// ([`Objects::Other`]): "as long as you control another Villain".
    Others(Filter),
    /// The number of permanents the filter accepts that one player named by the permanent with
    /// the ability controls: "as long as its controller controls no other creatures", "as long
    /// as the chosen player controls a nontoken permanent of the chosen color".
    ControlledBy(NamedPlayer, Filter),
    /// The most permanents the filter accepts for any one opponent of the controller of the
    /// permanent with the ability, whose "you" is that opponent: "as long as an opponent controls
    /// more lands than you". Several opponents' permanents are never added together.
    MostOpposingPermanents(Filter),
    /// The life total of the controller of the permanent with the ability ("you").
    Life,
    /// The lowest life total among that player's opponents: "as long as an opponent has 10 or
    /// less life". The opponents' life totals are never added together, because no card asks
    /// for their sum.
    LowestOpposingLife,
    /// The number of players whose life total compares so with their starting life total: "as long
    /// as an opponent's life total is less than half their starting life total".
    AtLife(LifeThreshold),
    /// The counters of a kind that the controller of the permanent with the ability has
    /// ([`Amount::PlayerCounters`]).
    PlayerCounters(CounterKind),
    /// The most counters of a kind that any one of that player's opponents has: "as long as an
    /// opponent has three or more poison counters". Their counters are never added together,
    /// because the words ask whether some one opponent has that many.
    MostOpposingCounters(CounterKind),
    /// The starting life total of that player, 20 or, in a Commander game, 40: "as long as your
    /// life total is greater than your starting life total".
    StartingLife,
    /// A multiple of the life total of the controller of the permanent with the ability: "as long as
    /// your life total is less than or equal to half your starting life total" compares twice it.
    LifeTimes(u8),
    /// Another amount and a number more: "at least 10 greater than your starting life total".
    Plus(u8, &'static Amount),
    /// The unspent mana of the controller of the permanent with the ability, or of their
    /// opponents in all.
    UnspentMana(Players),
    Hand,
    /// The fewest cards in any opponent's hand: "as long as an opponent has no cards in hand".
    FewestOpposingHand,
    /// The most cards in any opponent's hand: "as long as you have more cards in hand than each
    /// opponent".
    MostOpposingHand,
    /// The number of cards in the library of the controller of the permanent with the ability:
    /// "as long as there are no cards in your library".
    Library,
    /// The number of cards in the smallest library of any player still in the game: "as long as a
    /// library has twenty or fewer cards in it".
    SmallestLibrary,
    GraveyardCards(GraveyardScope, Filter),
    /// The greatest number of cards that pass the filter in any opponent's graveyard:
    /// "as long as an opponent has eight or more cards in their graveyard".
    MostOpposingGraveyard(Filter),
    GraveyardTypes(GraveyardScope),
    /// The number of different mana values among the cards in the named graveyards
    /// ([`Amount::Distinct`] of mana values): "as long as there are five or more mana values among
    /// cards in your graveyard".
    GraveyardManaValues(GraveyardScope),
    /// The number of cards in exile, whoever owns them: "unless there are seven or more cards in
    /// exile".
    ExiledCards,
    /// The number of cards in exile that the filter accepts and that the controller of the
    /// permanent with the ability owns, or that player's opponents together
    /// ([`exiled_owned`]): "as long as you own a card in exile that has an Adventure".
    OwnedInExile(Players, Filter),
    /// The number of card types among the cards exiled with the source (see
    /// [CR 607.2a](https://yawgatog.com/resources/magic-rules/#R6072a)): "The second ability
    /// refers only to cards in the exile zone that were put there as a result of an
    /// instruction to exile them in the first ability."
    ExiledWithThisTypes,
    /// The number of those cards exiled with the source (see
    /// [CR 607.2a](https://yawgatog.com/resources/magic-rules/#R6072a)).
    ExiledWithThis(ExiledCards),
    /// The devotion to the colors of the controller of the permanent with the ability
    /// ([`Amount::Devotion`]): the mana symbols of those colors among the mana costs of the
    /// permanents they control.
    Devotion(Colors),
    /// A tally of this turn of the controller of the permanent with the ability, their
    /// opponents or every player ([`Amount::Tally`]).
    Tally(Players, Tally),
    /// The number of different kinds of counters among the permanents the filter accepts, read
    /// for the controller of the permanent with the ability ([`Amount::Distinct`]).
    CounterKinds(Filter),
    /// The total number of counters of `kind` among the permanents the filter accepts, read
    /// for the controller of the permanent with the ability ([`Amount::Counters`]).
    CountersOn(Filter, CounterKind),
    /// The total number of counters of every kind among the permanents the filter accepts, read
    /// for the controller of the permanent with the ability ([`Amount::AllCounters`]): "as long as
    /// there are two or more counters among creatures you control".
    CountersAmong(Filter),
    /// The number of unlocked doors among the permanents the filter accepts, read for the
    /// controller of the permanent with the ability ([`Amount::UnlockedDoors`]).
    UnlockedDoors(Filter),
    /// The number of differently named dungeons that the controller of the permanent with the
    /// ability has completed ([`Amount::CompletedDungeonsDistinct`]). Completing one marks the
    /// layer results stale (`State::complete_dungeon`).
    CompletedDungeons,
    /// The number of creatures the permanent with the ability devoured as it entered
    /// ([`Amount::Devoured`]), which never changes: "if it devoured a creature".
    Devoured,
}

/// `amount` as a static ability's condition may compare it, or `None` for any other amount.
pub(super) fn counted(amount: &Amount) -> Option<Counted> {
    match amount {
        Amount::Fixed(n) => Some(Counted::Number(*n)),
        Amount::Counters(Objects::This, kind) => Some(Counted::Counters(*kind)),
        Amount::AllCounters(Objects::This) => Some(Counted::AllCounters),
        Amount::Count(Objects::All {
            zone: Zone::Battlefield,
            filter,
        }) if read_by_the_layers(*filter) => Some(Counted::Permanents(*filter)),
        Amount::Count(Objects::Other(Objects::All {
            zone: Zone::Battlefield,
            filter,
        })) if read_by_the_layers(*filter) => Some(Counted::Others(*filter)),
        Amount::Count(Objects::InZoneOf {
            zone: Zone::Battlefield,
            players: Players::ControllerOf(Objects::AttachedTo),
            filter,
        }) if read_by_the_layers(*filter) => {
            Some(Counted::ControlledBy(NamedPlayer::HostsController, *filter))
        }
        Amount::Count(Objects::InZoneOf {
            zone: Zone::Battlefield,
            players: Players::Chosen,
            filter,
        }) if read_by_the_layers(*filter) => {
            Some(Counted::ControlledBy(NamedPlayer::Chosen, *filter))
        }
        Amount::Most(
            Players::EachOpponent,
            Amount::Count(Objects::All {
                zone: Zone::Battlefield,
                filter,
            }),
        ) if read_by_the_layers(*filter) => Some(Counted::MostOpposingPermanents(*filter)),
        Amount::Count(Objects::InZoneOf {
            zone: Zone::Hand,
            players: Players::You,
            filter: Filter::Any,
        }) => Some(Counted::Hand),
        Amount::Fewest(
            Players::EachOpponent,
            Amount::Count(Objects::InZoneOf {
                zone: Zone::Hand,
                players: Players::You,
                filter: Filter::Any,
            }),
        ) => Some(Counted::FewestOpposingHand),
        Amount::Most(
            Players::EachOpponent,
            Amount::Count(Objects::InZoneOf {
                zone: Zone::Hand,
                players: Players::You,
                filter: Filter::Any,
            }),
        ) => Some(Counted::MostOpposingHand),
        Amount::Count(Objects::All {
            zone: Zone::Library,
            filter: Filter::Whose(Players::You),
        }) => Some(Counted::Library),
        Amount::Count(Objects::InZoneOf {
            zone: Zone::Graveyard,
            players: Players::You,
            filter,
        }) if reads_printed(*filter) => {
            Some(Counted::GraveyardCards(GraveyardScope::Controller, *filter))
        }
        Amount::Count(Objects::InZoneOf {
            zone: Zone::Graveyard,
            players: Players::ControllerOf(Objects::AttachedTo),
            filter,
        }) if reads_printed(*filter) => Some(Counted::GraveyardCards(
            GraveyardScope::AttachedController,
            *filter,
        )),
        Amount::Most(
            Players::EachOpponent,
            Amount::Count(Objects::InZoneOf {
                zone: Zone::Graveyard,
                players: Players::You,
                filter,
            }),
        ) if reads_printed(*filter) => Some(Counted::MostOpposingGraveyard(*filter)),
        Amount::Count(Objects::All {
            zone: Zone::Exile,
            filter: Filter::Any,
        }) => Some(Counted::ExiledCards),
        Amount::Count(
            objects @ Objects::All {
                zone: Zone::Exile, ..
            },
        ) => exiled_owned(objects).map(|(owners, quality)| Counted::OwnedInExile(owners, quality)),
        Amount::Life(Players::You) => Some(Counted::Life),
        Amount::PlayerCounters(Players::You, kind) => Some(Counted::PlayerCounters(*kind)),
        Amount::Most(Players::EachOpponent, Amount::PlayerCounters(Players::You, kind)) => {
            Some(Counted::MostOpposingCounters(*kind))
        }
        Amount::Times(times, Amount::Life(Players::You)) => Some(Counted::LifeTimes(*times)),
        Amount::StartingLife(Players::You) => Some(Counted::StartingLife),
        Amount::PlayersWho(..) => LifeThreshold::of(amount).map(Counted::AtLife),
        Amount::Plus(more, amount) => counted_plus(*more, amount),
        Amount::Fewest(Players::EachOpponent, Amount::Life(Players::You)) => {
            Some(Counted::LowestOpposingLife)
        }
        Amount::Fewest(
            Players::EachPlayer,
            Amount::Count(Objects::InZoneOf {
                zone: Zone::Library,
                players: Players::You,
                filter: Filter::Any,
            }),
        ) => Some(Counted::SmallestLibrary),
        Amount::UnspentMana(players @ (Players::You | Players::EachOpponent)) => {
            Some(Counted::UnspentMana(*players))
        }
        Amount::Count(objects) if let Some(cards) = ExiledCards::of(objects) => {
            Some(Counted::ExiledWithThis(cards))
        }
        Amount::Distinct(vellum_card::Quality::CardType, Objects::ExiledWithThis) => {
            Some(Counted::ExiledWithThisTypes)
        }
        Amount::Distinct(vellum_card::Quality::CardType, objects) => {
            GraveyardScope::of(objects).map(Counted::GraveyardTypes)
        }
        Amount::Distinct(vellum_card::Quality::ManaValue, objects) => {
            GraveyardScope::of(objects).map(Counted::GraveyardManaValues)
        }
        Amount::Distinct(
            vellum_card::Quality::CounterKind,
            Objects::All {
                zone: Zone::Battlefield,
                filter,
            },
        ) if read_by_the_layers(*filter) => Some(Counted::CounterKinds(*filter)),
        Amount::Counters(
            Objects::All {
                zone: Zone::Battlefield,
                filter,
            },
            kind,
        ) if read_by_the_layers(*filter) => Some(Counted::CountersOn(*filter, *kind)),
        Amount::AllCounters(Objects::All {
            zone: Zone::Battlefield,
            filter,
        }) if read_by_the_layers(*filter) => Some(Counted::CountersAmong(*filter)),
        Amount::UnlockedDoors(Objects::All {
            zone: Zone::Battlefield,
            filter,
        }) if read_by_the_layers(*filter) => Some(Counted::UnlockedDoors(*filter)),
        Amount::Devotion {
            players: Players::You,
            colors,
        } => Some(Counted::Devotion(*colors)),
        Amount::CompletedDungeonsDistinct(Players::You) => Some(Counted::CompletedDungeons),
        Amount::Devoured(Objects::This) => Some(Counted::Devoured),
        Amount::Tally(players, tally, Span::ThisTurn) if !tally.is_flag() => {
            tally_players(*players).map(|players| Counted::Tally(players, *tally))
        }
        Amount::X
        | Amount::ThatMany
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
        | Amount::Sum(..)
        | Amount::Quotient(..)
        | Amount::Difference(..)
        | Amount::AbsoluteDifference(..)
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
        | Amount::MatchingManaValues(_)
        | Amount::AllPlayerCounters(_)
        | Amount::ManaValue(_)
        | Amount::TotalToxic(_)
        | Amount::StickerTotal { .. }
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
        | Amount::BasePower(_)
        | Amount::OfEach(_)
        | Amount::PlayerCounters(..)
        | Amount::Life(_)
        | Amount::Most(..)
        | Amount::Fewest(..)
        | Amount::PlayersWithMore(..)
        | Amount::PlayersWithAtLeastMore(..)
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
        | Amount::DamageTakenThisTurnFrom(..)
        | Amount::DamageBySourceThisTurn(_)
        | Amount::AttacksThisTurn(_)
        | Amount::GreatestExiledThisTurn(_)
        | Amount::LargestStoredResultGroup(_)
        | Amount::DamageDealtByThisToPlayerThisTurn(_)
        | Amount::AsCast(_)
        | Amount::DieResult
        | Amount::WereAttached(_)
        | Amount::AttachedToRecipient(_)
        | Amount::WerePermanents(_)
        | Amount::BushidoPoints(_)
        | Amount::Greatest(..)
        | Amount::Least(..)
        | Amount::Distinct(..)
        | Amount::Party(_) => None,
    }
}

/// The number of cards in the smallest library, each player's own or the one they share. A player
/// who has left the game has none (see CR 800.4a).
#[cold]
#[inline(never)]
pub(super) fn smallest_library<L: Layout>(s: &State<L>) -> usize {
    (s.players().in_seat_order())
        .map(|player| s.library(player).len())
        .min()
        .unwrap_or(0)
}

/// A number more than `amount`, if that is one a condition may compare. Out of line, because a
/// function that calls itself is never inlined, and most conditions compare no such sum.
#[cold]
#[inline(never)]
fn counted_plus(more: u8, amount: &'static Amount) -> Option<Counted> {
    counted(amount).map(|_| Counted::Plus(more, amount))
}

/// The filter of "the number of different powers among [permanents]" ([`Amount::Distinct`] of powers),
/// read for the controller of the permanent with the ability, if `amount` is one the layers'
/// results can count. Power is a result of layer 7, so only a condition read after every layer
/// has applied may compare it ([`supported_after_layers`]).
pub(super) fn different_powers(amount: &Amount) -> Option<Filter> {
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

/// The tally a static ability's condition compares only for whether it happened this turn
/// ([`Tally::reads_flag`]), with its players and whether it asks that it happened: "as long as
/// you've committed a crime this turn". `None` for any other condition.
pub(super) fn flag_compared(condition: &Condition) -> Option<(Players, Tally, bool)> {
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
        | Players::YouAndTarget(_)
        | Players::ControllerOf(_)
        | Players::OpponentsOfController(_)
        | Players::OwnerOf(_)
        | Players::Enchanted
        | Players::ThatPlayer
        | Players::DefendingPlayer
        | Players::ModeChooser
        | Players::GiftRecipient
        | Players::Chosen
        | Players::MostLife
        | Players::NotedInDraft(_)
        | Players::LeastLife
        | Players::EachTeammate
        | Players::Who(..)
        | Players::SubgameNonwinners
        | Players::ClashOpponent
        | Players::RightOfController
        | Players::NextSeated(..)
        | Players::OneOfChosen
        | Players::OtherChosen
        | Players::WhoChose(_)
        | Players::ChosenForCost
        | Players::YouAndChosen
        | Players::YouAndThatPlayer
        | Players::YouAndDefendingPlayer
        | Players::YouAndAttacked
        | Players::Unable
        | Players::OpponentsUnable
        | Players::SacrificedThisWay
        | Players::AttackedThisTurn
        | Players::ControllerWhenBlockedBy { .. }
        | Players::LostLifeThisTurn
        | Players::TargetOrController(_)
        | Players::DamagedOpponents
        | Players::VotingWithYou(_)
        | Players::YouAnd(_)
        | Players::DamagedThisWay
        | Players::Unpaid
        | Players::HighestRollers
        | Players::WithNumber(_)
        | Players::DidntDiscard(_)
        | Players::DidntDiscardCount { .. }
        | Players::DealtCombatDamageByThisThisTurn
        | Players::AttackedByThisTurn(_)
        | Players::OpponentsWhoAttackedYou
        | Players::OpponentsWho(_)
        | Players::OpponentsControllingMore(_)
        | Players::ControllingMostPermanents
        | Players::EachOther(_) => None,
    }
}

/// How many counters of `kind` `player` has (see CR 122.1), out of line: few games read them.
#[cold]
#[inline(never)]
pub(super) fn player_counters<L: crate::layout::Layout>(
    s: &crate::state::State<L>,
    player: crate::ids::Seat,
    kind: CounterKind,
) -> i64 {
    use crate::layout::Number as _;
    s.player_counters_of(player, kind).to_i64()
}

#[cfg(test)]
mod tests {
    use vellum_card::{Comparison, Types};

    use super::super::{inputs_read, reads_results, shared, supported, watched};
    use super::*;
    use crate::static_ability::Inputs;

    /// "As long as its controller controls no other creatures", of what an Aura enchants.
    #[test]
    fn each_aura_counts_what_its_own_hosts_controller_controls() {
        static THEIRS: Objects = Objects::InZoneOf {
            zone: Zone::Battlefield,
            players: &Players::ControllerOf(Objects::AttachedTo),
            filter: Filter::Types(Types::CREATURE),
        };
        let condition =
            Condition::Compare(Amount::Count(&THEIRS), Comparison::AtMost, Amount::Fixed(1));
        assert!(supported(&condition));
        assert!(reads_results(&condition));
        assert!(watched(&condition) && !shared(&condition));
        assert_eq!(inputs_read(&condition), Inputs::NONE);
    }

    /// "As long as an opponent controls more lands than you": every permanent with it that one
    /// player controls gets the same answer, and a filter the layers can't read is refused.
    #[test]
    fn the_most_permanents_of_one_opponent_is_read_of_the_layers() {
        const YOURS: Filter = Filter::Whose(&Players::You);
        static TAPPED_LANDS: Amount = Amount::Count(&Objects::All {
            zone: Zone::Battlefield,
            filter: Filter::All(&[Filter::Types(Types::LAND), Filter::Tapped, YOURS]),
        });
        static GOADED: Amount = Amount::Count(&Objects::All {
            zone: Zone::Battlefield,
            filter: Filter::All(&[Filter::Goaded, YOURS]),
        });
        let most = |amount| {
            Condition::Compare(
                Amount::Most(Players::EachOpponent, amount),
                Comparison::MoreThan,
                Amount::Fixed(1),
            )
        };
        let condition = most(&TAPPED_LANDS);
        assert!(supported(&condition));
        assert!(reads_results(&condition));
        assert!(watched(&condition) && shared(&condition));
        assert_eq!(inputs_read(&condition), Inputs::TAPPED);
        assert!(!supported(&most(&GOADED)));
    }
}
