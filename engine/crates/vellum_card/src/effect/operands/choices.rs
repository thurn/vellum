//! The operands of an instruction that asks players to choose.

use super::separated::separated;
use super::{Operands, chosen};
use crate::effect::{
    Amount, ChoiceEffect, CounterChoice, JointChoice, LeftRight, Objects, Players, Span, Tally,
};
use crate::filter::Filter;

/// The expressions `choice` holds.
// A filter held by value can't join the arm of one held by reference.
#[allow(clippy::match_same_arms)]
pub(super) const fn held(choice: &ChoiceEffect) -> Operands<'_> {
    match choice {
        ChoiceEffect::ChooseSecretly { .. }
        | ChoiceEffect::RememberOpponentSecretly
        | ChoiceEffect::NoteUnnotedCreatureType
        | ChoiceEffect::CreateOneOf { .. }
        | ChoiceEffect::ChooseUnchosenCardCopy(_)
        | ChoiceEffect::GuessUnused { .. }
        | ChoiceEffect::ChooseLandOrNonlandOpponentGuesses
        | ChoiceEffect::ChooseLandOrNonlandRevealUntil
        | ChoiceEffect::ChooseLandOrNonlandRevealUntilAnyOrder
        | ChoiceEffect::ChooseColors
        | ChoiceEffect::GreatestExiledTakesExtraTurn
        | ChoiceEffect::FlipCoinsRange(_)
        | ChoiceEffect::FlipUntilLoss
        | ChoiceEffect::OpponentAtRandom { .. }
        | ChoiceEffect::OtherOpponentAtRandom
        | ChoiceEffect::PlayerAtRandom
        | ChoiceEffect::AddOneCounterEach(_)
        | ChoiceEffect::FlipPair { .. }
        | ChoiceEffect::ResultTable(_)
        | ChoiceEffect::ClaimPrize(_)
        | ChoiceEffect::AssignPair { .. }
        | ChoiceEffect::FlipUntilLossOrStop { .. }
        // The votes were counted already, and `then` has operands of its own.
        | ChoiceEffect::ForEachVote { .. } => Operands::NONE,
        ChoiceEffect::ChooseAcrossPlayers {
            players,
            tap,
            among,
            ..
        } => Operands {
            also: Some(tap),
            ..Operands::of_players(players).filter(Some(among))
        },
        ChoiceEffect::ChooseForEachPlayer { players, among, .. }
        | ChoiceEffect::ChooseOneForEachPlayer { players, among, .. }
        | ChoiceEffect::Counters(CounterChoice::PutCounterSacrificeRest {
            players, among, ..
        })
        | ChoiceEffect::ChooseCardInEachGraveyard { players, among, .. }
        | ChoiceEffect::EachChoosesOwn { players, among }
        | ChoiceEffect::PayItsManaCostOrSacrifice { players, among } => {
            Operands::of_players(players).filter(Some(among))
        }
        ChoiceEffect::ModifyInChosenOrder {
            player, objects, ..
        } => Operands {
            objects: Some(objects),
            ..Operands::of_players(player)
        },
        ChoiceEffect::StoreRollResults { object, .. }
        | ChoiceEffect::RerollStoredResults(object) => Operands::of_objects(object),
        ChoiceEffect::DistinctByOpponents(filter) => Operands::NONE.filter(Some(filter)),
        ChoiceEffect::EachChoosesUnchosenOfOthers(filter)
        | ChoiceEffect::EachMayChoosePermanent(filter) => Operands::NONE.filter(Some(filter)),
        ChoiceEffect::DistinctByOpponentsAmong { among, filter } => {
            Operands::of_objects(among).filter(Some(filter))
        }
        ChoiceEffect::RollToVisit(players) => Operands::of_players(players),
        ChoiceEffect::PayItsReducedManaCostOrSacrifice { of, .. } => Operands::of_objects(of),
        ChoiceEffect::PlaceSticker {
            player, on, spec, ..
        } => {
            let held = Operands {
                objects: Some(on),
                ..Operands::of_players(player)
            };
            match spec.free_up_to {
                Some(cap) => held.amount(cap),
                None => held,
            }
        }
        ChoiceEffect::EachTakesFromRight { filter } => Operands::NONE.filter(Some(filter)),
        ChoiceEffect::ChooseParty(players) => {
            Operands::of_players(players).filter(Some(&Filter::PARTY_MEMBER))
        }
        ChoiceEffect::ExilePair(first, second) => Operands {
            also: Some(second),
            ..Operands::NONE.filter(Some(first))
        },
        ChoiceEffect::PhaseOutUnchosen { except, .. } => Operands::of_objects(except),
        ChoiceEffect::UnlessSacrifices {
            player,
            count,
            filter,
            ..
        } => Operands::of_players(player)
            .amount(count)
            .filter(Some(filter)),
        ChoiceEffect::DealDamageToCreatureOrPlayer { amount } => Operands::NONE.amount(amount),
        ChoiceEffect::ChooseSource(filter)
        | ChoiceEffect::DealHalfOfSpellsDamage { spells: filter } => {
            Operands::of_players(&crate::Players::You).filter(Some(filter))
        }
        ChoiceEffect::NoteUnnotedTypeOf(objects)
        | ChoiceEffect::ControllersMayHaveYouDraw { objects, .. } => Operands::of_objects(objects),
        c @ (ChoiceEffect::RevealForDestroyed { .. }
        | ChoiceEffect::Linked(_)
        | ChoiceEffect::SacrificeByFilters { .. }
        | ChoiceEffect::ChooseByTypeSacrificeRest { .. }
        | ChoiceEffect::DealDividedDamage { .. }
        | ChoiceEffect::ChooseUntilUnpaid { .. }
        | ChoiceEffect::MayRevealAnyNumberFromHand { .. }
        | ChoiceEffect::RevealHandAndTopChooseBottom { .. }
        | ChoiceEffect::BalanceToFewest
        | ChoiceEffect::RotateNonlands(_)
        | ChoiceEffect::ClaimFromNext { .. }
        | ChoiceEffect::EachChoosesByType { .. }
        | ChoiceEffect::KeepAmountSacrificeRest { .. }
        | ChoiceEffect::KeepInHandDiscardRest { .. }
        | ChoiceEffect::ExchangeChosenControl { .. }
        | ChoiceEffect::CreateCopiesForControllers { .. }
        | ChoiceEffect::CreateCopyOfOne { .. }
        | ChoiceEffect::VoteForOne { .. }
        | ChoiceEffect::ExilePiles { .. }
        | ChoiceEffect::MayCopyCardThatLeft { .. }
        | ChoiceEffect::ExileThroughValue { .. }
        | ChoiceEffect::CastWithinOrHand { .. }
        | ChoiceEffect::CastCounteredInExile
        | ChoiceEffect::SacrificeFromHitThenReveal
        | ChoiceEffect::KeepSharingWithChosen
        | ChoiceEffect::BidLife
        | ChoiceEffect::RedistributeLifeTotals
        | ChoiceEffect::AlternateExileFromHand { .. }
        | ChoiceEffect::KeepInGraveyardExileRest { .. }
        | ChoiceEffect::SacrificeInChosenOrder { .. }
        | ChoiceEffect::ChooseOneOfEach { .. }
        | ChoiceEffect::EachPlayerChoosesOneOfEach { .. }
        | ChoiceEffect::SeparateEachChosenByOpponent { .. }
        | ChoiceEffect::NameCardOpponentGuessesInHand { .. }
        | ChoiceEffect::Counters(CounterChoice::PutChosenCounterKind { .. })
        | ChoiceEffect::ExileOneOfOwn { .. }
        | ChoiceEffect::PutTappedFromEither { .. }
        | ChoiceEffect::GuessChosenManaValue { .. }
        | ChoiceEffect::GuessAbove { .. }
        | ChoiceEffect::OneOfBy { .. }
        | ChoiceEffect::ChooseWithMostLife(_)
        | ChoiceEffect::CollectOptions { .. }
        | ChoiceEffect::SeparatePermanentsRandom { .. }
        | ChoiceEffect::EachPlayerSecretlyChoosesNumber
        | ChoiceEffect::EachPlayerRevealsSecretNumber
        | ChoiceEffect::OpponentsBidForExiled { .. }
        | ChoiceEffect::ReturnOneOf { .. }
        | ChoiceEffect::ReturnByPermanentType { .. }
        | ChoiceEffect::ReturnWithinPower { .. }
        | ChoiceEffect::EachPlayerChoosesCreatureType { .. }
        | ChoiceEffect::EachPlayerChoosesCreatureTypeSparing { .. }
        | ChoiceEffect::EachChoosesCreatureTypeThenCards) => chosen::held(c),
        ChoiceEffect::AttachToEach {
            recipients,
            from: _,
            filter,
        } => Operands::NONE.objects(recipients).filter(Some(filter)),
        ChoiceEffect::ChooseOwnedFrom {
            from,
            owners,
            filter,
        } => Operands::of_players(owners)
            .objects(from)
            .filter(Some(filter)),
        ChoiceEffect::RevealUntilCapped(capped) => Operands::of_players(&capped.player)
            .filter(Some(&capped.filter))
            .amount(&capped.cards),
        ChoiceEffect::RevealUntilMatches {
            count,
            filter,
            take,
            ..
        } => {
            let base = Operands::NONE.amount(count).filter(Some(filter));
            match take {
                crate::RevealSelection::OnePerColor(objects) => base.objects(objects),
                crate::RevealSelection::AllMatches | crate::RevealSelection::AnyMatches => base,
            }
        }
        ChoiceEffect::RollGroup(crate::GroupRoll {
            players,
            count,
            bonus,
            ..
        }) => Operands {
            size: Some(bonus),
            ..Operands::of_players(players).amount(count)
        },
        ChoiceEffect::FlipUntilAllHeads { with, .. } => Operands::of_players(with),
        ChoiceEffect::BidLifeBetween { bidders, .. } => Operands::of_players(bidders),
        ChoiceEffect::Vote { .. }
        | ChoiceEffect::SecretVote { .. }
        | ChoiceEffect::SecretPlayerVote { .. }
        | ChoiceEffect::SecretVoteForPlayers { .. }
        | ChoiceEffect::JoinMana { .. } => Operands::of_players(&Players::EachPlayer),
        ChoiceEffect::SecretSelections { choosers, among } => Operands {
            objects: Some(among),
            ..Operands::of_players(choosers)
        },
        ChoiceEffect::VoteForCards { among, .. }
        | ChoiceEffect::SecretVoteForCreatures { among, .. } => {
            Operands::of_players(&Players::EachPlayer).filter(Some(among))
        }
        ChoiceEffect::FlipForOpponents { .. } | ChoiceEffect::SecretBinary { .. } => {
            Operands::of_players(&Players::EachOpponent)
        }
        ChoiceEffect::SecretCreatureVote | ChoiceEffect::SecretCreaturePair => {
            static CREATURE: crate::Filter = crate::Filter::Types(crate::Types::CREATURE);
            Operands::of_players(&Players::EachPlayer).filter(Some(&CREATURE))
        }
        ChoiceEffect::DraftExiled { .. } => Operands::of_objects(&Objects::ExiledThisWay),
        ChoiceEffect::ChoosePermanentColorForMana(players)
        | ChoiceEffect::Counters(CounterChoice::TimeTravel(players))
        | ChoiceEffect::FlipCoinEachPlayer { players }
        | ChoiceEffect::SecretNumbers { players, .. }
        | ChoiceEffect::SecretNumbersKept { players, .. }
        | ChoiceEffect::DiscardOrSacrifice { players, .. } => Operands::of_players(players),
        ChoiceEffect::Counters(
            CounterChoice::RemoveAnyCountersAmong { among: on, .. }
            | CounterChoice::RemoveUpToAmong { among: on, .. }
            | CounterChoice::RemoveAnyKindsAmong { among: on }
            | CounterChoice::PutOrRemoveCounter { on, .. }
            | CounterChoice::AdjustEachCounterKind { on }
            | CounterChoice::AddCountersOfChoice { objects: on, .. },
        )
        | ChoiceEffect::FlipCoinForEach { among: on }
        | ChoiceEffect::ReturnEitherFace(on)
        | ChoiceEffect::ControlAtRandom(on)
        | ChoiceEffect::ChooseForManaValue(on)
        | ChoiceEffect::DistributeControlToOpponents(on)
        | ChoiceEffect::AddManaCostOf(on)
        | ChoiceEffect::ModifyOneOf { objects: on, .. }
        | ChoiceEffect::CopyLandsOfChosenType { model: on } => Operands::of_objects(on),
        ChoiceEffect::LeftRight(LeftRight::Divide { among }) => Operands::NONE.filter(Some(among)),
        ChoiceEffect::LeftRight(LeftRight::LabelAttackers { attackers }) => {
            Operands::of_objects(attackers)
        }
        ChoiceEffect::LookThenOffer { first, second } => Operands {
            filter: Some(first),
            also: Some(second),
            ..Operands::NONE
        },
        ChoiceEffect::TemptWithTokens { count, .. }
        | ChoiceEffect::OfferTokensTogether { count, .. } => Operands::NONE.amount(count),
        ChoiceEffect::ChooseLetter(_) => Operands::NONE,
        ChoiceEffect::WithOpponent { eligible, .. } => Operands::of_players(eligible),
        ChoiceEffect::Joint(joint) => joint_held(joint),
        ChoiceEffect::Counters(CounterChoice::PutUpTo { objects, most, .. }) => {
            Operands::of_objects(objects).amount(most)
        }
        ChoiceEffect::Counters(CounterChoice::RepeatPlacedCounters(on)) => {
            Operands::of_players(&Players::ThatPlayer).objects(on)
        }
        ChoiceEffect::Counters(CounterChoice::PutEachKindAmong { among, onto }) => {
            Operands::of_objects(among).objects(onto)
        }
        ChoiceEffect::Counters(
            CounterChoice::MoveAnyNumber { from, to, .. }
            | CounterChoice::DistributeMovedCounters { from, to, .. }
            | CounterChoice::MoveCountersAmong { from, to, .. }
            | CounterChoice::MoveChosenCounters { from, to, .. }
            | CounterChoice::SpreadChosenKind { from, to, .. }
            | CounterChoice::SubstituteEachKind {
                among: from,
                onto: to,
                ..
            },
        ) => Operands::of_objects(from).objects(to),
        ChoiceEffect::Counters(
            CounterChoice::AddEachCounterKind { to }
            | CounterChoice::DuplicateCounterKind { to }
            | CounterChoice::AddOrRemoveCounterKind { to },
        ) => chosen::to_recipients(to),
        ChoiceEffect::SeparatePermanents {
            whose,
            among,
            chooser,
            ..
        } => Operands {
            others: Some(chooser),
            ..Operands::of_players(whose).filter(Some(among))
        },
        choice @ ChoiceEffect::SeparateObjects { .. } => separated(choice),
    }
}

/// [`held`] of a joint choice. The instructions it holds are read as its branches.
const fn joint_held(joint: &JointChoice) -> Operands<'_> {
    match joint {
        JointChoice::OfferEach { players, .. } => Operands::of_players(players),
        // It reads each player's cards drawn this turn, which a table keeps a count of only
        // for a game with a card that names it here.
        JointChoice::DrawThenGain { players, .. } | JointChoice::DrawThenOffer { players, .. } => {
            Operands::of_players(players).amount(&DRAWN)
        }
        JointChoice::CollectEach { first, among, .. } => Operands::of_players(first).objects(among),
        JointChoice::TapOneForEach { players, among, .. }
        | JointChoice::CountersOnChosen { players, among, .. } => {
            Operands::of_players(players).filter(Some(among))
        }
        JointChoice::NoStrongerThanYours(among) => {
            Operands::of_players(&Players::EachOpponent).filter(Some(among))
        }
        JointChoice::OwnThenOwn { first, then, among } => Operands {
            others: Some(then),
            ..Operands::of_players(first).filter(Some(among))
        },
        JointChoice::BalanceDiscardingFirst => Operands::of_players(&Players::EachPlayer),
        JointChoice::ShuffleSearchers
        | JointChoice::KeepColorByController
        | JointChoice::DistinctPlayers(_) => Operands::NONE,
    }
}

static DRAWN: Amount = Amount::Tally(Players::You, Tally::CardsDrawn, Span::ThisTurn);
