//! The replacements of damage, tokens, counters and turns, and the pairs of event and rewrite that
//! the engine refuses.
//!
//! Implements: none. Checks whether the engine supports a replacement effect definition.

use super::damage::damage_match;
use super::unreplaced::Unreplaced;
use super::{damage, reads_players};
use crate::event::{ReplacementKind, Replaces};
use crate::filter::reads;
use vellum_card::{Filter, Objects, Players, Replaced, Rewrite};

/// Whether a filter of the permanents that get counters names an object the rules can't read: a
/// filter read without a resolution knows no object, so it would accept no permanent. The rules
/// compare the permanent with the ability themselves
/// ([`vellum_card::Replacement::is_of_its_own_counters`]).
fn names_unread_object(objects: &Filter) -> bool {
    matches!(objects, Filter::OneOf(of) if **of != Objects::This)
}

/// `mask` with the kinds of event that a replacement adds, for one that `kinds` does not
/// classify itself: of damage, tokens, counters and turns. It refuses every pair of event and
/// rewrite that neither accepts.
pub(super) fn with_objects(
    mut mask: Replaces,
    replaces: Replaced,
    rewrite: Rewrite,
) -> Result<Replaces, Unreplaced> {
    match (replaces, rewrite.explicit_counter_count()) {
        (Replaced::Proliferate(players), Rewrite::Multiply(n)) if n > 1 => {
            reads_players(players)?;
            mask = mask | ReplacementKind::Proliferate;
        }
        (Replaced::Explore(_), Rewrite::ExploreTwice) => {
            mask = mask | ReplacementKind::Explore;
        }
        (Replaced::Explore(_), Rewrite::ScryFirst(n)) if n > 0 => {
            mask = mask | ReplacementKind::Explore;
        }
        (Replaced::Connive(_), Rewrite::DrawFirst(1..)) => {
            mask = mask | ReplacementKind::Connive;
        }
        (Replaced::ThisUntapsInUntapStep, Rewrite::RemoveCounterToUntap(_))
        | (Replaced::UntapsInUntapStep(_), Rewrite::RemoveAllCountersInsteadOfUntapping(_)) => {
            mask = mask | ReplacementKind::Untap;
        }
        (Replaced::BeginStep(vellum_card::TurnStep::Draw), Rewrite::MaySkipStepForLife(1..)) => {
            mask = mask | ReplacementKind::BeginStep;
        }
        (Replaced::BeginTurn, Rewrite::MaySkipTurnToUntap) => {
            mask = mask | ReplacementKind::BeginTurn;
        }
        (Replaced::BeginExtraTurn(players), Rewrite::SkipExtraTurn) => {
            reads_players(players)?;
            mask = mask | ReplacementKind::BeginTurn;
        }
        (Replaced::Damage(matching), _) if damage::is_replaced(matching, rewrite) => {
            damage_match(matching)?;
            mask = mask | ReplacementKind::Damage;
        }
        (
            Replaced::Damage(matching),
            Rewrite::PreventAndMill(players)
            | Rewrite::PreventAndMillTimes {
                players,
                times: 2..,
            },
        ) => {
            damage_match(matching)?;
            reads_players(players)?;
            mask = mask | ReplacementKind::Damage;
        }
        // It changes the life lost to damage, so nothing that rewrites the damage itself reads it.
        (Replaced::DamageTo(players), Rewrite::DamageLifeFloor(1..)) => {
            reads_players(players)?;
            mask = mask | ReplacementKind::DamageLifeFloor;
        }
        // A redirection (see CR 614.9) is to the permanent with the ability or its host.
        (
            Replaced::DamageTo(players),
            Rewrite::PreventAll
            | Rewrite::PreventAndPutCounter(_)
            | Rewrite::DealtTo(vellum_card::Objects::AttachedTo | vellum_card::Objects::This),
        ) => {
            reads_players(players)?;
            mask = mask | ReplacementKind::Damage;
        }
        // `(None, Also)` is what a shield of the same face does once it has prevented damage: it
        // replaces no event by itself, and the card's check holds its body.
        // The affected player chooses whether it or another shield applies first, which decides
        // how much it carries (see CR 616.1), and its body may ask its controller something too.
        // The step or resolution that deals the damage, combat damage among them, must be able
        // to pause there.
        (Replaced::None, Rewrite::Also)
        | (
            Replaced::DamageToThis,
            Rewrite::PreventAndAddCounters(_)
            | Rewrite::PreventAndPutCounter(_)
            | Rewrite::PreventAndRemoveOneCounter(_)
            | Rewrite::PreventAlwaysAndRemoveOneCounter(_)
            | Rewrite::PreventAndRemoveCounters(..)
            | Rewrite::PreventAndRemoveUpTo(_)
            | Rewrite::PreventOnePerCounterRemoved(_)
            | Rewrite::PreventRemoveAndCreateTokens(..)
            | Rewrite::PreventRemoveAndDistribute { .. }
            | Rewrite::PreventAndTrigger(_)
            | Rewrite::PreventAndSourceControllerDraws
            | Rewrite::PreventAndGiveToOpponent
            | Rewrite::InsteadSacrificePermanents
            | Rewrite::DealAndClearPriorDamage,
        )
        | (Replaced::NoncombatDamageToThis, Rewrite::PreventAndAddCounters(_))
        | (Replaced::AllLoyaltyFromDamage(_), Rewrite::LeaveOneLoyalty) => {
            mask = mask | ReplacementKind::Damage;
        }
        // Only a multiplier reads the types of the tokens (the rules' `replacement::tokens`).
        (Replaced::Tokens { players, .. }, Rewrite::Multiply(n)) if n > 1 => {
            reads_players(players)?;
            mask = mask | ReplacementKind::Tokens;
        }
        (
            Replaced::Tokens {
                players, of: None, ..
            },
            Rewrite::PlusTokenTo(types, _),
        ) if !types.is_empty() => {
            reads_players(players)?;
            mask = mask | ReplacementKind::Tokens;
        }
        // "You may instead": the player who would create the tokens is the one who chooses.
        (
            Replaced::Tokens {
                players: Players::You,
                of: None,
                first_each_turn: false,
            },
            Rewrite::MayCreateInstead([_, ..]),
        )
        | (
            Replaced::Tokens {
                players: Players::You,
                of: None,
                first_each_turn: true,
            },
            Rewrite::FirstTokensAsChosenCopies(_),
        )
        | (Replaced::TokensOfSubtypes(_), Rewrite::ReplaceWithTokens([_, ..])) => {
            mask = mask | ReplacementKind::Tokens;
        }
        (
            Replaced::Tokens {
                players, of: None, ..
            }
            | Replaced::TokensOfSubtype { players, .. },
            Rewrite::PlusToken(_),
        )
        | (
            Replaced::Tokens {
                players, of: None, ..
            },
            Rewrite::PlusTokenEach(_),
        ) => {
            if !reads(&players) {
                return Err(Unreplaced::Players);
            }
            mask = mask | ReplacementKind::Tokens;
        }
        // "Are created instead": which tokens have one of the types is asked of each.
        (
            Replaced::Tokens {
                players,
                of: Some(types),
                first_each_turn: false,
            },
            Rewrite::CreateInstead(_),
        ) if !types.is_empty() => {
            reads_players(players)?;
            mask = mask | ReplacementKind::Tokens;
        }
        // No format has a planar deck, so nothing planeswalks and the replacement never applies
        // (see CR 701.31a).
        (Replaced::Planeswalk, Rewrite::OrderPlanarTopTwo) => {}
        (Replaced::Surveil(players), Rewrite::Plus(n)) if n > 0 => {
            reads_players(players)?;
            mask = mask | ReplacementKind::Surveil;
        }
        (Replaced::Scry(players), Rewrite::DrawInstead) => {
            reads_players(players)?;
            mask = mask | ReplacementKind::Scry;
        }
        (Replaced::Scry(players), Rewrite::Plus(n)) if n > 0 => {
            reads_players(players)?;
            mask = mask | ReplacementKind::Scry;
        }
        (Replaced::ModularCounters(_), Rewrite::Plus(n)) if n > 0 => {
            mask = mask | ReplacementKind::Counters;
        }
        (
            Replaced::Tokens {
                players, of: None, ..
            },
            Rewrite::Plus(n),
        ) if n > 0 => {
            reads_players(players)?;
            mask = mask | ReplacementKind::Tokens;
        }
        (
            Replaced::Tokens {
                players, of: None, ..
            },
            Rewrite::MayCreateCopiesOf(vellum_card::Objects::AttachedTo),
        ) => {
            reads_players(players)?;
            mask = mask | ReplacementKind::Tokens;
        }
        (Replaced::Counters { objects, .. }, _) if names_unread_object(objects) => {
            return Err(Unreplaced::Rewrite);
        }
        (Replaced::Counters { by, players, .. }, Rewrite::Multiply(n)) if n > 1 => {
            for named in [by, players].into_iter().flatten() {
                reads_players(named)?;
            }
            mask = mask | ReplacementKind::Counters;
        }
        (
            Replaced::Counters { by, players, .. },
            Rewrite::Plus(1..) | Rewrite::Minus(1..) | Rewrite::HalveRoundedDown,
        ) => {
            for named in [by, players].into_iter().flatten() {
                reads_players(named)?;
            }
            mask = mask | ReplacementKind::Counters;
        }
        // "If you would get one or more poison counters": the rule its body starts is for the
        // player who would get them, "you".
        (
            Replaced::Counters {
                by: None,
                only_effects: false,
                players: Some(players),
                ..
            },
            Rewrite::OneThenChangeRule,
        ) => {
            if players != Players::You {
                return Err(Unreplaced::Players);
            }
            mask = mask | ReplacementKind::Counters;
        }
        (
            Replaced::None
            | Replaced::ThisEnters
            | Replaced::ThisTransforms
            | Replaced::ThisAttaches(_)
            | Replaced::ThisTurnedFaceUp
            | Replaced::Draw(..)
            | Replaced::DrawOfAny(_)
            | Replaced::PutInto(..)
            | Replaced::PutIntoNotCycled(..)
            | Replaced::Dies(_)
            | Replaced::OtherDies(_)
            | Replaced::Enters { .. }
            | Replaced::EntersNotCastFromHand(_)
            | Replaced::EntersPlayed(_)
            | Replaced::EntersFor { .. }
            | Replaced::EntersFromExile(_)
            | Replaced::Discarded
            | Replaced::DiscardedByOpponent
            | Replaced::ControllerDiscardsByOpponent
            | Replaced::ControllerDiscardsByEffect
            | Replaced::ThisPutInto(_)
            | Replaced::ThisEntersUnpaid
            | Replaced::ThisDies
            | Replaced::ThisLeaves
            | Replaced::Learn
            | Replaced::Planeswalk
            | Replaced::Destroyed(_)
            | Replaced::DestroyedMatching(_)
            | Replaced::NextEnter(_)
            | Replaced::BeginTurn
            | Replaced::BeginStep(_)
            | Replaced::BeginExtraTurn(_)
            | Replaced::ThisUntapsInUntapStep
            | Replaced::UntapsInUntapStep(_)
            | Replaced::Damage(_)
            | Replaced::DamageTo(_)
            | Replaced::DamageToThis
            | Replaced::NoncombatDamageToThis
            | Replaced::AllLoyaltyFromDamage(_)
            | Replaced::Tokens { .. }
            | Replaced::TokensOfSubtype { .. }
            | Replaced::TokensOfSubtypes(_)
            | Replaced::ModularCounters(_)
            | Replaced::Mill(_)
            | Replaced::GainLifeByOwnSpellOrAbility
            | Replaced::GainLife(_)
            | Replaced::LosingGame(_)
            | Replaced::LifeReducedToZeroOrLess
            | Replaced::LoseLife(_)
            | Replaced::RadiationLoss
            | Replaced::CoinFlips { .. }
            | Replaced::VillainousChoice(_)
            | Replaced::CopySpell(_)
            | Replaced::RollDie(_)
            | Replaced::Explore(_)
            | Replaced::Connive(_)
            | Replaced::Proliferate(_)
            | Replaced::Surveil(_)
            | Replaced::Scry(_)
            | Replaced::SearchLibrary(_)
            | Replaced::CounteredByYou
            | Replaced::Counters { .. },
            Rewrite::None
            | Rewrite::ToZone(_)
            | Rewrite::ToZoneWithCounter(..)
            | Rewrite::ToZoneWithCounters(..)
            | Rewrite::ExileLinked
            | Rewrite::ExileThenTrigger(_)
            | Rewrite::ExileUntilNextEndStep(_)
            | Rewrite::EntersTapped
            | Rewrite::EntersTappedAndAttacking
            | Rewrite::EntersUntapped
            | Rewrite::NoteLifeTotal
            | Rewrite::PayLifeAsEnters
            | Rewrite::PayLifeAsEntersUpTo(_)
            | Rewrite::LoseLifeAsEnters(_)
            | Rewrite::ExileSourceAndSetLife(_)
            | Rewrite::TransformAndSetLifeOrLose(_)
            | Rewrite::DrawInstead
            | Rewrite::LoseThatMuchLife
            | Rewrite::GainNoLife
            | Rewrite::GainThatMuchLife
            | Rewrite::EntersPrepared
            | Rewrite::BecomesDay
            | Rewrite::Sunburst
            | Rewrite::Compleated
            | Rewrite::OrderPlanarTopTwo
            | Rewrite::ThenSacrifice(_)
            | Rewrite::ForEach { .. }
            | Rewrite::Tribute(_)
            | Rewrite::EntersUnderChosenOpponent
            | Rewrite::EntersUnder(_)
            | Rewrite::EntersAttachedToChosen(_)
            | Rewrite::MayAttachTo(_)
            | Rewrite::ChoosePermanent { .. }
            | Rewrite::ExchangeRulesTextWithChosen(_)
            | Rewrite::PutCounterOnControlled { .. }
            | Rewrite::LookAtHand(_)
            | Rewrite::NameFromHands(..)
            | Rewrite::MayAddCounter { .. }
            | Rewrite::EntersTappedUnlessFewLands(_)
            | Rewrite::EntersTappedUnlessYouControl(..)
            | Rewrite::EntersTappedUnlessPayLife(_)
            | Rewrite::EnterTappedForCounters(..)
            | Rewrite::RevealOrControlCounter { .. }
            | Rewrite::EntersTappedUnlessRevealOrControl(_)
            | Rewrite::EntersTappedUnlessReveal(_)
            | Rewrite::ReturnToBattlefield
            | Rewrite::EntersWithCounters(..)
            | Rewrite::EnterWithRolledCounters(_)
            | Rewrite::EnterWithRolledBasePt { .. }
            | Rewrite::EntersWithCountersAs(..)
            | Rewrite::WithEachCounterKindOn(_)
            | Rewrite::EnterModified(_)
            | Rewrite::EntersWithCountersAnd(..)
            | Rewrite::EntersWithCountersAndAbility(..)
            | Rewrite::MaySkipTurnToUntap
            | Rewrite::SkipExtraTurn
            | Rewrite::SplitOpponentDraw
            | Rewrite::DrawFromBottom
            | Rewrite::ExileAndTakeTurn
            | Rewrite::RemoveCounterToUntap(_)
            | Rewrite::RemoveAllCountersInsteadOfUntapping(_)
            | Rewrite::Instead
            | Rewrite::MaySkipStepForLife(_)
            | Rewrite::ToHandRevealedUnplayable
            | Rewrite::MayInstead
            | Rewrite::ToLibraryBottom
            | Rewrite::MayToLibraryTop
            | Rewrite::Also
            | Rewrite::Dredge(_)
            | Rewrite::Choose(..)
            | Rewrite::ChooseByOpponent(_)
            | Rewrite::ChooseOpponentSecretly
            | Rewrite::ChooseNamesWithOpponent { .. }
            | Rewrite::ChooseRandomNumber { .. }
            | Rewrite::ChooseCard(_)
            | Rewrite::ChooseSharedCardType(_)
            | Rewrite::ChooseKeywords { .. }
            | Rewrite::Multiply(_)
            | Rewrite::Plus(_)
            | Rewrite::OneThenChangeRule
            | Rewrite::PlusAmount(_)
            | Rewrite::PreventCounted(_)
            | Rewrite::PreventCountedPerSource(_)
            | Rewrite::MayPreventCounted(_)
            | Rewrite::AtLeast(_)
            | Rewrite::PlusToken(_)
            | Rewrite::PlusTokenTo(..)
            | Rewrite::PlusTokenEach(_)
            | Rewrite::ReplaceWithTokens(_)
            | Rewrite::EntersWithChoiceOfCounters(_)
            | Rewrite::EntersWithChosenCounters { .. }
            | Rewrite::EntersWithCounterChoice { .. }
            | Rewrite::WinFlips
            | Rewrite::FlipTwoIgnoreOne
            | Rewrite::AdditionalVillainousChoice
            | Rewrite::ExtraSpellCopy
            | Rewrite::ExtraDieIgnoreLowest
            | Rewrite::ExtraDieChooseIgnored
            | Rewrite::AdjustDie { .. }
            | Rewrite::PaidRerollOnce(_)
            | Rewrite::ExchangeDieWithBasePt { .. }
            | Rewrite::ExtraPlanarDie
            | Rewrite::ScryFirst(_)
            | Rewrite::ExploreTwice
            | Rewrite::DrawFirst(_)
            | Rewrite::Madness
            | Rewrite::DealtTo(_)
            | Rewrite::DealtToItsController
            | Rewrite::RedirectNext { .. }
            | Rewrite::RedirectNextEvent { .. }
            | Rewrite::RedirectAllFrom { .. }
            | Rewrite::RedirectNextToController { .. }
            | Rewrite::RedirectAllToController
            | Rewrite::DealtToPlayer(_)
            | Rewrite::AlsoDealtToController
            | Rewrite::RemoveCountersInstead(_)
            | Rewrite::MayBeDealtToYou
            | Rewrite::SetDamage(_)
            | Rewrite::MultiplyNext { .. }
            | Rewrite::PreventAll
            | Rewrite::PreventAndAddCounters(_)
            | Rewrite::PreventAndPutCounter(_)
            | Rewrite::PreventAndRemoveOneCounter(_)
            | Rewrite::PreventAlwaysAndRemoveOneCounter(_)
            | Rewrite::InsteadDamagedPlayerMills
            | Rewrite::InsteadDamagedPlayerExiles
            | Rewrite::CountersOnThisAndDamagedPlayerMills(_)
            | Rewrite::DestroyInsteadOnce
            | Rewrite::InsteadSacrificePermanents
            | Rewrite::DealAndClearPriorDamage
            | Rewrite::PreventAndRemoveCounters(..)
            | Rewrite::PreventAndRemoveUpTo(_)
            | Rewrite::PreventOnePerCounterRemoved(_)
            | Rewrite::PreventRemoveAndCreateTokens(..)
            | Rewrite::PreventRemoveAndDistribute { .. }
            | Rewrite::PreventAndTrigger(_)
            | Rewrite::PreventAndMill(_)
            | Rewrite::MayCreateInstead(_)
            | Rewrite::CreateInstead(_)
            | Rewrite::PreventAndMillTimes { .. }
            | Rewrite::PreventAndBothDrawHalf
            | Rewrite::PreventAndSourceControllerDraws
            | Rewrite::PreventAndGiveToOpponent
            | Rewrite::Regenerate
            | Rewrite::PreventHalfRoundedUp
            | Rewrite::PreventAndExileTop
            | Rewrite::ExileGraveyardOrLose
            | Rewrite::PreventAndExileFromGraveyard
            | Rewrite::PreventAndGainLife
            | Rewrite::PreventAndAddCountersToDamaged(_)
            | Rewrite::PreventAndCreateTokens(_)
            | Rewrite::PreventAndShuffleIntoLibrary
            | Rewrite::ExileAndMayPlayFree
            | Rewrite::LeaveOneLoyalty
            | Rewrite::Prevent(_)
            | Rewrite::PreventAllBut(_)
            | Rewrite::PreventAllIfAtMost(_)
            | Rewrite::AtMost(_)
            | Rewrite::DealtToSourceController
            | Rewrite::PreventAllIfSharesColor
            | Rewrite::CreateUnder(_)
            | Rewrite::HalveRoundedDown
            | Rewrite::EnterAsCopyOf(_)
            | Rewrite::DamageLifeFloor(_)
            | Rewrite::Minus(_)
            | Rewrite::AsCounters(_)
            | Rewrite::AsCountersOnThis(_)
            | Rewrite::SearchTop(_)
            | Rewrite::MayRevealToLibraryTop
            | Rewrite::EffectDiscardToTop
            | Rewrite::EntersUnless { .. }
            | Rewrite::SacrificeAllFirst(_)
            | Rewrite::EntersAsFlippedForm(_)
            | Rewrite::EntersAsForm(_)
            | Rewrite::EnterAsCopy { .. }
            | Rewrite::EnterAsCopyWithCounter { .. }
            | Rewrite::EnterAsCopyGaining { .. }
            | Rewrite::EnterAsCopyThenGain { .. }
            | Rewrite::EnterAsCopyWithCounters { .. }
            | Rewrite::CopyOneExilePair { .. }
            | Rewrite::EnterAsCopyWithCopiedCounters { .. }
            | Rewrite::RevealAndPutOnBottom
            | Rewrite::RevealAndShuffleIntoLibrary
            | Rewrite::ShuffleIntoLibrary
            | Rewrite::MayCreateCopiesOf(_)
            | Rewrite::FirstTokensAsChosenCopies(_)
            | Rewrite::AttachToChosenPlayer
            | Rewrite::BecomeCopyOf { .. },
        ) => return Err(Unreplaced::Rewrite),
    }
    Ok(mask)
}
