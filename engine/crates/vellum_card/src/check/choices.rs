//! Choices made as an instruction is reached ([`ChoiceEffect`]), and the cost that reveals one of
//! them ([`crate::CostAction::RevealChoice`]).

use super::rooms::same_name;
use super::{Checked, Malformed};
use crate::ability::{Ability, AbilityKind, Behavior, ModePicks};
use crate::continuous::{ChosenKind, Duration, Modification, Rewrite};
use crate::definition::CardDef;
use crate::effect::{Amount, Branches, ChoiceEffect, CounterChoice, Effect, Objects, Players};
use crate::filter::Filter;
use crate::ids::{Zone, ZoneSet};
use crate::prompt::Shape;

/// Whether the engine can find the objects a [`crate::CostPart::Choose`] names before anything
/// resolves: those of one zone, or of several.
pub(super) const fn choosable(objects: &Objects) -> bool {
    if let Objects::And(one, other) = objects {
        choosable(one) && choosable(other)
    } else {
        matches!(objects, Objects::All { .. })
    }
}

/// Whether an [`Effect::ChooseValue`] of `kind` may offer only the values `filter` accepts
/// ([`Malformed::ChosenAmong`]).
pub(super) const fn narrows(kind: ChosenKind, filter: Filter) -> bool {
    matches!(
        (kind, filter),
        (ChosenKind::CardName, _)
            | (
                ChosenKind::CardType,
                Filter::Types(_) | Filter::Not(&Filter::Types(_))
            )
            | (
                ChosenKind::CreatureType,
                Filter::Not(&Filter::SubtypeWord(_))
            )
            | (ChosenKind::Player, Filter::Whose(_))
    )
}

/// Whether `choice` is one the engine asks: a secret choice among two or more creature types,
/// one pick for each player, one of two or more tokens, a counter put or removed, or one of up to
/// eight different card names.
#[expect(
    clippy::too_many_lines,
    reason = "one exhaustive match, an arm per choice effect"
)]
pub(super) const fn choice(choice: &ChoiceEffect) -> Checked {
    match choice {
        ChoiceEffect::ChooseSecretly { kind, among } => {
            if matches!(kind, ChosenKind::CreatureType) && among.len() > 1 {
                Ok(())
            } else {
                Err(Malformed::SecretChoice)
            }
        }
        ChoiceEffect::EachPlayerChoosesOneOfEach { zone, prompt, .. } => {
            if matches!(zone, Zone::Battlefield | Zone::Hand)
                && matches!(prompt.purpose.shape(), Shape::Pick)
                && prompt.most == 1
            {
                Ok(())
            } else {
                Err(Malformed::Chosen)
            }
        }
        ChoiceEffect::ChooseAcrossPlayers { each, .. } => {
            if *each > 0 {
                Ok(())
            } else {
                Err(Malformed::Chosen)
            }
        }
        ChoiceEffect::ChooseForEachPlayer { prompt, .. }
        | ChoiceEffect::ChooseOneOfEach { prompt, .. }
        | ChoiceEffect::ChooseOneForEachPlayer { prompt, .. }
        | ChoiceEffect::ChooseCardInEachGraveyard { prompt, .. } => {
            if matches!(prompt.purpose.shape(), Shape::Pick) && prompt.most == 1 {
                Ok(())
            } else {
                Err(Malformed::Chosen)
            }
        }
        // Keeping no card would be "exile all graveyards".
        ChoiceEffect::KeepInGraveyardExileRest { keep: 0, .. } => Err(Malformed::Chosen),
        ChoiceEffect::Counters(CounterChoice::AddCountersOfChoice { options, .. }) => {
            if options.len() < 2 {
                return Err(Malformed::NoCounters);
            }
            let mut seen = [false; crate::counter::CounterKind::ALL.len()];
            let mut i = 0;
            while i < options.len() {
                let (kind, count) = options[i];
                if count == 0 || seen[kind as usize] {
                    return Err(Malformed::NoCounters);
                }
                seen[kind as usize] = true;
                i += 1;
            }
            Ok(())
        }
        ChoiceEffect::KeepInGraveyardExileRest { .. }
        | ChoiceEffect::NoteUnnotedCreatureType
        | ChoiceEffect::NoteUnnotedTypeOf(_)
        | ChoiceEffect::RerollStoredResults(Objects::This)
        | ChoiceEffect::Counters(
            CounterChoice::TimeTravel(_)
            | CounterChoice::RepeatPlacedCounters(_)
            | CounterChoice::PutUpTo { .. }
            | CounterChoice::PutOrRemoveCounter { .. }
            | CounterChoice::PutEachKindAmong { .. }
            | CounterChoice::AdjustEachCounterKind { .. }
            | CounterChoice::AddEachCounterKind { .. }
            | CounterChoice::MoveAnyNumber { .. }
            | CounterChoice::RemoveAnyCountersAmong { .. }
            | CounterChoice::RemoveUpToAmong { .. }
            | CounterChoice::RemoveAnyKindsAmong { .. }
            | CounterChoice::MoveCountersAmong { .. }
            | CounterChoice::MoveChosenCounters { .. }
            | CounterChoice::SpreadChosenKind { .. }
            | CounterChoice::SubstituteEachKind { .. }
            | CounterChoice::DistributeMovedCounters { .. }
            | CounterChoice::DuplicateCounterKind { .. }
            | CounterChoice::AddOrRemoveCounterKind { .. }
            | CounterChoice::PutCounterSacrificeRest { .. },
        )
        | ChoiceEffect::ReturnEitherFace(_)
        | ChoiceEffect::OneOfBy { .. }
        | ChoiceEffect::ReturnOneOf { .. }
        | ChoiceEffect::ReturnByPermanentType { .. }
        | ChoiceEffect::ReturnWithinPower { .. }
        | ChoiceEffect::ChooseOwnedFrom { .. }
        | ChoiceEffect::AttachToEach { .. }
        | ChoiceEffect::ControlAtRandom(_)
        | ChoiceEffect::ChooseForManaValue(_)
        | ChoiceEffect::LeftRight(_)
        | ChoiceEffect::DistributeControlToOpponents(_)
        | ChoiceEffect::RotateNonlands(_)
        | ChoiceEffect::EachTakesFromRight { .. }
        | ChoiceEffect::ClaimFromNext { .. }
        | ChoiceEffect::EachChoosesByType { .. }
        | ChoiceEffect::AddManaCostOf(_)
        | ChoiceEffect::CopyLandsOfChosenType { .. }
        | ChoiceEffect::SeparatePermanents { .. }
        | ChoiceEffect::SeparateEachChosenByOpponent { .. }
        | ChoiceEffect::SeparateObjects { .. }
        | ChoiceEffect::ChooseLandOrNonlandOpponentGuesses
        | ChoiceEffect::GuessChosenManaValue { .. }
        | ChoiceEffect::GuessAbove { .. }
        | ChoiceEffect::ChooseLandOrNonlandRevealUntil
        | ChoiceEffect::ChooseLandOrNonlandRevealUntilAnyOrder
        | ChoiceEffect::GreatestExiledTakesExtraTurn
        | ChoiceEffect::ChooseColors
        | ChoiceEffect::RememberOpponentSecretly
        | ChoiceEffect::ChoosePermanentColorForMana(_)
        | ChoiceEffect::EachPlayerChoosesCreatureType { .. }
        | ChoiceEffect::EachPlayerChoosesCreatureTypeSparing { .. }
        | ChoiceEffect::EachPlayerSecretlyChoosesNumber
        | ChoiceEffect::EachPlayerRevealsSecretNumber
        | ChoiceEffect::OpponentsBidForExiled { .. }
        | ChoiceEffect::FlipCoinEachPlayer { .. }
        | ChoiceEffect::FlipUntilLoss
        | ChoiceEffect::OpponentAtRandom { .. }
        | ChoiceEffect::OtherOpponentAtRandom
        | ChoiceEffect::PlayerAtRandom
        | ChoiceEffect::AddOneCounterEach(_)
        | ChoiceEffect::ChooseWithMostLife(_)
        | ChoiceEffect::DealDamageToCreatureOrPlayer { .. }
        | ChoiceEffect::ChooseSource(_)
        | ChoiceEffect::FlipCoinForEach { .. }
        | ChoiceEffect::FlipPair { .. }
        | ChoiceEffect::FlipForOpponents { .. }
        // What it follows is checked with the dice (`dice::ability`).
        | ChoiceEffect::AssignPair { .. }
        | ChoiceEffect::FlipUntilAllHeads { .. }
        | ChoiceEffect::DraftExiled { .. }
        | ChoiceEffect::BidLife
        | ChoiceEffect::BidLifeBetween { .. }
        | ChoiceEffect::RedistributeLifeTotals
        | ChoiceEffect::AlternateExileFromHand { .. }
        | ChoiceEffect::RevealForDestroyed { .. }
        | ChoiceEffect::Linked(_)
        | ChoiceEffect::ChooseByTypeSacrificeRest { .. }
        | ChoiceEffect::PayItsManaCostOrSacrifice { .. }
        | ChoiceEffect::DealDividedDamage { .. }
        | ChoiceEffect::MayRevealAnyNumberFromHand { .. }
        | ChoiceEffect::RevealHandAndTopChooseBottom { .. }
        | ChoiceEffect::NameCardOpponentGuessesInHand { .. }
        | ChoiceEffect::FlipUntilLossOrStop { .. }
        | ChoiceEffect::LookThenOffer { .. }
        | ChoiceEffect::TemptWithTokens { .. }
        | ChoiceEffect::OfferTokensTogether { .. }
        | ChoiceEffect::WithOpponent { .. }
        | ChoiceEffect::ChooseLetter(_)
        | ChoiceEffect::Joint(_)
        | ChoiceEffect::BalanceToFewest
        | ChoiceEffect::KeepAmountSacrificeRest { .. }
        | ChoiceEffect::KeepInHandDiscardRest { .. }
        | ChoiceEffect::ChooseParty(_)
        | ChoiceEffect::ExchangeChosenControl { .. }
        | ChoiceEffect::CreateCopiesForControllers { .. }
        | ChoiceEffect::VoteForOne { .. }
        | ChoiceEffect::VoteForCards { .. }
        | ChoiceEffect::SecretCreatureVote
        | ChoiceEffect::SecretCreaturePair
        | ChoiceEffect::SecretPlayerVote { .. }
        | ChoiceEffect::SecretVoteForPlayers { .. }
        | ChoiceEffect::SecretVoteForCreatures { .. }
        | ChoiceEffect::SecretBinary { .. }
        // Only the permanents an ability carries keep what they were once they have left.
        | ChoiceEffect::CreateCopyOfOne {
            among: crate::Objects::Carried,
        }
        | ChoiceEffect::ExilePiles { .. }
        | ChoiceEffect::UnlessSacrifices { .. }
        | ChoiceEffect::ControllersMayHaveYouDraw { .. }
        | ChoiceEffect::MayCopyCardThatLeft { .. }
        | ChoiceEffect::ExileThroughValue { .. }
        | ChoiceEffect::CastWithinOrHand { .. }
        | ChoiceEffect::CastCounteredInExile
        | ChoiceEffect::RevealUntilMatches { .. }
        | ChoiceEffect::DistinctByOpponents(_)
        | ChoiceEffect::DistinctByOpponentsAmong { .. }
        | ChoiceEffect::EachChoosesUnchosenOfOthers(_)
        | ChoiceEffect::EachChoosesCreatureTypeThenCards
        | ChoiceEffect::PayItsReducedManaCostOrSacrifice { .. }
        | ChoiceEffect::EachChoosesOwn { .. }
        | ChoiceEffect::EachMayChoosePermanent(_)
        | ChoiceEffect::ExilePair(..)
        | ChoiceEffect::PhaseOutUnchosen { .. }
        | ChoiceEffect::DiscardOrSacrifice { .. }
        | ChoiceEffect::SacrificeFromHitThenReveal
        | ChoiceEffect::ForEachVote { .. }
        | ChoiceEffect::JoinMana { .. }
        | ChoiceEffect::ModifyInChosenOrder { .. }
        // Anybody can roll, and the prize is checked as the instruction it is.
        | ChoiceEffect::RollToVisit(_)
        | ChoiceEffect::ClaimPrize(_)
        | ChoiceEffect::KeepSharingWithChosen => Ok(()),
        ChoiceEffect::CreateCopyOfOne { .. } => Err(Malformed::Copy),
        // An instruction that places no sticker says nothing.
        ChoiceEffect::PlaceSticker { spec, .. } => {
            if spec.limit > 0 {
                Ok(())
            } else {
                Err(Malformed::Chosen)
            }
        }
        // One option has nothing to vote between, and a tally is kept for each.
        ChoiceEffect::Vote { options, .. } | ChoiceEffect::SecretVote { options, .. } => {
            if options.len() > 1 && options.len() <= ChoiceEffect::MOST_VOTE_OPTIONS {
                Ok(())
            } else {
                Err(Malformed::Chosen)
            }
        }
        // One number has nothing to choose between, a guess of 0 would read as none, and the source
        // remembers each number as it does a mode.
        ChoiceEffect::GuessUnused { first, last } => {
            if *first > 0 && *first < *last && ((*last - *first) as usize) < ModePicks::MAX_MODES {
                Ok(())
            } else {
                Err(Malformed::Chosen)
            }
        }
        // One number has nothing to choose between, and a state dealt for one player finds who
        // chose before them among these players.
        ChoiceEffect::SecretNumbers { players, max } => {
            let known = matches!(
                players,
                Players::YouAndTarget(_) | Players::EachPlayer | Players::EachOpponent
            );
            if known && *max > 1 {
                Ok(())
            } else {
                Err(Malformed::Chosen)
            }
        }
        // As above: every player is asked, so there are at least two numbers, and a state dealt
        // for one player takes those who chose before them to be among all players.
        ChoiceEffect::SecretNumbersKept { players, least } => {
            if matches!(players, Players::EachPlayer) && *least < u8::MAX as u16 {
                Ok(())
            } else {
                Err(Malformed::Chosen)
            }
        }
        // Only these are among those a state dealt for one player finds to have chosen before them.
        ChoiceEffect::SecretSelections { choosers, .. } => {
            if matches!(
                choosers,
                Players::YouAndTarget(_) | Players::EachPlayer | Players::EachOpponent
            ) {
                Ok(())
            } else {
                Err(Malformed::Chosen)
            }
        }
        // One instruction for each answer, of which a yes or no has two.
        ChoiceEffect::CollectOptions {
            options, effects, ..
        } => {
            let answers = if options.len() == 1 { 2 } else { options.len() };
            if answers > 1
                && answers <= ChoiceEffect::MOST_COLLECTED
                && effects.len() == answers
            {
                Ok(())
            } else {
                Err(Malformed::Chosen)
            }
        }
        // One kind has nothing to choose between.
        ChoiceEffect::Counters(CounterChoice::PutChosenCounterKind { kinds, .. }) => {
            if kinds.len() > 1 {
                Ok(())
            } else {
                Err(Malformed::Chosen)
            }
        }
        ChoiceEffect::ChooseUntilUnpaid { cost, .. } => {
            if cost.x == 0 {
                Ok(())
            } else {
                Err(Malformed::Chosen)
            }
        }
        // A reveal-until reads one library, as `Effect::RevealUntil` does.
        ChoiceEffect::RevealUntilCapped(capped) => {
            if matches!(
                capped.player,
                Players::EachPlayer | Players::EachOpponent | Players::EachOther(_)
            ) {
                Err(Malformed::ExilePlayer)
            } else if capped.then.sorting().is_some() {
                Err(Malformed::NotYet(
                    "PutTo::BattlefieldIfElseHand of a reveal that stops at a number of cards",
                ))
            } else {
                Ok(())
            }
        }
        // One type has no order to choose.
        ChoiceEffect::SacrificeInChosenOrder { filters, .. } => orders_card_types(filters),
        // One filter is `Effect::SacrificeChosen`, and the walk reads two.
        ChoiceEffect::SacrificeByFilters { filters, .. } => {
            if filters.len() == 2 {
                Ok(())
            } else {
                Err(Malformed::Chosen)
            }
        }
        // Permanents in one pile would all be sacrificed, with nothing to choose.
        ChoiceEffect::SeparatePermanentsRandom { piles, .. } => {
            if *piles >= 2 && *piles as usize <= ChoiceEffect::MOST_PILES {
                Ok(())
            } else {
                Err(Malformed::Chosen)
            }
        }
        // Those are the zones whose objects a player has: what they control on the battlefield,
        // and the cards of their own hand and graveyard.
        ChoiceEffect::ExileOneOfOwn { zones, .. } => {
            let own = ZoneSet::BATTLEFIELD
                .union(ZoneSet::HAND)
                .union(ZoneSet::GRAVEYARD);
            if !zones.is_empty() && own.includes(*zones) {
                Ok(())
            } else {
                Err(Malformed::Chosen)
            }
        }
        ChoiceEffect::PutTappedFromEither { zones, .. } => {
            let allowed = ZoneSet::HAND.union(ZoneSet::GRAVEYARD);
            if !zones.is_empty() && allowed.includes(*zones) {
                Ok(())
            } else {
                Err(Malformed::Chosen)
            }
        }
        ChoiceEffect::RollGroup(crate::GroupRoll {
            players,
            count,
            sides,
            bonus,
            highest_only,
            then,
        }) => super::dice::group(players, (count, *sides, *highest_only), bonus, then),
        ChoiceEffect::ResultTable(results) => super::dice::rows(results),
        // The two abilities are linked (see CR 706.8c), so the results are the permanent's own.
        ChoiceEffect::StoreRollResults {
            object: Objects::This,
            sides,
            count,
        } => {
            if *sides > 1 && *count > 0 {
                Ok(())
            } else {
                Err(Malformed::Chosen)
            }
        }
        ChoiceEffect::StoreRollResults { .. } | ChoiceEffect::RerollStoredResults(_) => {
            Err(Malformed::NotYet(
                "stored results of anything but the ability's own permanent",
            ))
        }
        // With no coin to flip, or more flips to win than coins, a clause could never happen.
        ChoiceEffect::FlipCoinsRange(flips) => match flips.if_all_won {
            _ if flips.min == 0 || flips.min > flips.max => Err(Malformed::Chosen),
            Some((n, _)) if n == 0 || n > flips.max => Err(Malformed::Chosen),
            Some(_) | None => Ok(()),
        },
        ChoiceEffect::CreateOneOf { tokens } => {
            if tokens.len() > 1 && all_different(tokens) {
                Ok(())
            } else {
                Err(Malformed::TokenChoice)
            }
        }
        // Each option lists only what the objects become, which its wording says.
        ChoiceEffect::ModifyOneOf {
            duration, options, ..
        } => {
            if matches!(duration, Duration::EndOfTurn) && options.len() > 1 && all_become(options) {
                Ok(())
            } else {
                Err(Malformed::Chosen)
            }
        }
        ChoiceEffect::ChooseUnchosenCardCopy(names) => {
            if names.is_empty() || names.len() > ModePicks::MAX_MODES || !names_differ(names) {
                Err(Malformed::CopiedNames)
            } else {
                Ok(())
            }
        }
    }
}

/// Only an activated ability copies a card by a name not chosen before: the names chosen are kept
/// past its source's departure for the abilities of it on the stack, not for waiting triggers.
pub(super) const fn copies_unchosen(ability: &Ability, choice: &ChoiceEffect) -> Checked {
    if !matches!(ability.kind(), AbilityKind::Activated) {
        return Err(Malformed::NotYet(
            "choosing an unchosen card name to copy in anything but an activated ability",
        ));
    }
    self::choice(choice)
}

/// Whether no two of `names` are the same.
const fn names_differ(names: &[&str]) -> bool {
    let mut i = 0;
    while i < names.len() {
        let mut j = i + 1;
        while j < names.len() {
            if same_name(names[i], names[j]) {
                return false;
            }
            j += 1;
        }
        i += 1;
    }
    true
}

/// Whether no two of `tokens` have the same name, by which a player tells them apart.
const fn all_different(tokens: &[&'static CardDef]) -> bool {
    let mut i = 0;
    while i < tokens.len() {
        let mut j = i + 1;
        while j < tokens.len() {
            if same_name(tokens[i].name, tokens[j].name) {
                return false;
            }
            j += 1;
        }
        i += 1;
    }
    true
}

/// Whether each option of a [`ChoiceEffect::ModifyOneOf`] says only what its objects become:
/// colors, a creature type, card types and fixed base power and toughness, after losing all
/// abilities or not.
const fn all_become(options: &[&[Modification]]) -> bool {
    let mut i = 0;
    while i < options.len() {
        let mut j = 0;
        while j < options[i].len() {
            if !matches!(
                options[i][j],
                Modification::LoseAllAbilities
                    | Modification::SetColorWords(_)
                    | Modification::SetSubtypeWord(_)
                    | Modification::SetTypes(_)
                    | Modification::SetBasePt(Amount::Fixed(_), Amount::Fixed(_))
            ) {
                return false;
            }
            j += 1;
        }
        i += 1;
    }
    true
}

/// Whether each cost that reveals a secret choice is on a face with an ability that makes one
/// ([CR 607.2d]): "The second ability refers only to a choice made as a result of the first
/// ability."
///
/// [CR 607.2d]: https://yawgatog.com/resources/magic-rules/#R6072d
pub(super) const fn revealed(abilities: &[Ability]) -> Checked {
    let mut i = 0;
    while i < abilities.len() {
        if let Some(kind) = abilities[i].cost().reveals_secret()
            && !any_chooses_secretly(abilities, matches!(kind, ChosenKind::Opponent))
        {
            return Err(Malformed::SecretChoice);
        }
        i += 1;
    }
    Ok(())
}

/// Whether one of `abilities` secretly chooses an opponent, as it resolves or as the permanent enters, or with `opponent` false a creature type.
const fn any_chooses_secretly(abilities: &[Ability], opponent: bool) -> bool {
    let mut i = 0;
    while i < abilities.len() {
        if opponent
            && let Some(replacement) = abilities[i].replacement()
            && matches!(replacement.rewrite, Rewrite::ChooseOpponentSecretly)
        {
            return true;
        }
        if let Behavior::Data(effect) = abilities[i].body()
            && chooses_secretly(effect, opponent)
        {
            return true;
        }
        i += 1;
    }
    false
}

/// Whether `effect` is a secret choice of an opponent, or with `opponent` false of a creature type,
/// or a sequence or an option with one in it.
const fn chooses_secretly(effect: &Effect, opponent: bool) -> bool {
    let chosen = if opponent {
        matches!(
            effect,
            Effect::Choice(ChoiceEffect::RememberOpponentSecretly)
        )
    } else {
        matches!(effect, Effect::Choice(ChoiceEffect::ChooseSecretly { .. }))
    };
    if chosen {
        return true;
    }
    match effect.branches() {
        Branches::Sequence(effects) | Branches::OneOf(effects) => {
            let mut i = 0;
            while i < effects.len() {
                if chooses_secretly(&effects[i], opponent) {
                    return true;
                }
                i += 1;
            }
            false
        }
        Branches::May(then) | Branches::If { then, .. } => chooses_secretly(then, opponent),
        Branches::Unless(..)
        | Branches::ForEachPlayer(_)
        | Branches::FirstWilling(..)
        | Branches::ForEachObject(_)
        | Branches::Repeat { .. }
        | Branches::Within(_)
        | Branches::Table(..)
        | Branches::Flips(_)
        | Branches::Single => false,
    }
}

/// Whether `filters` are two or more card types to choose an order for, each named once. One
/// type has no order to choose.
const fn orders_card_types(filters: &[crate::Filter]) -> Checked {
    let mut types = 0;
    let mut i = 0;
    while i < filters.len() {
        let crate::Filter::Types(one) = filters[i] else {
            return Err(Malformed::Chosen);
        };
        if !one.0.is_power_of_two() || types & one.0 != 0 {
            return Err(Malformed::Chosen);
        }
        types |= one.0;
        i += 1;
    }
    if i > 1 {
        Ok(())
    } else {
        Err(Malformed::Chosen)
    }
}
