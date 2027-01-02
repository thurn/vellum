//! What a replacement effect of a number (tokens created, counters put) does to it.
//!
//! Implements: none. The module above applies them.

use vellum_card::{AddedToken, Subtype, Types, Words};
use vellum_kernel::UnsignedNumber;

use crate::card::Rewrite;
use crate::fixed::Full;

/// What a replacement effect of a number (tokens created, counters put) does to it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(in crate::replacement) enum Change {
    /// Multiplies the count by N.
    Multiply(u8),
    /// Transform the source and set its controller's life total. Which source matters
    /// even if two replacements give the same number.
    TransformAndSetLife(u8),
    /// Replaces a life gain event with losing that much life instead
    /// ([`Rewrite::LoseThatMuchLife`]).
    LoseThatMuchLife,
    /// Replaces a life gain event with nothing ([`Rewrite::GainNoLife`]).
    GainNoLife,
    /// Replaces a loss of life with gaining that much ([`Rewrite::GainThatMuchLife`]).
    GainThatMuchLife,
    /// Replaces a life gain event with drawing that many cards instead ([`Rewrite::DrawInstead`]).
    DrawInstead,
    /// Multiplies by N the counts of the tokens with one of these types
    /// ([`vellum_card::Replacement::multiplies_tokens_of`]).
    MultiplyOf(u8, Types),
    /// Adds N to the count.
    Plus(u8),
    /// Takes N from the count, which stops at zero ([`Rewrite::Minus`]), as compleated does from
    /// loyalty counters ([`Rewrite::Compleated`]).
    Minus(u8),
    /// Halves the count, rounded down ([`Rewrite::HalveRoundedDown`]).
    Halve,
    /// Makes the count one ([`Rewrite::OneThenChangeRule`]).
    One,
    /// Adds a token of another kind beside those counted ([`Rewrite::PlusToken`],
    /// [`Rewrite::PlusTokenTo`]).
    PlusToken(AddedToken),
    /// Adds that many of a token of another kind beside every token counted
    /// ([`Rewrite::PlusTokenEach`]).
    PlusEach(AddedToken),
    /// Makes that many of each of these tokens instead of the tokens with one of these
    /// subtypes, read through these words of the text that names them
    /// ([`Rewrite::ReplaceWithTokens`]).
    Replace(&'static [Subtype], &'static [AddedToken], Words),
    /// Offers that many of one of these tokens instead of all of them
    /// ([`Rewrite::MayCreateInstead`]).
    Instead(&'static [AddedToken]),
    /// Offers that many copies of a permanent instead of all of them
    /// ([`Rewrite::MayCreateCopiesOf`], [`Rewrite::FirstTokensAsChosenCopies`]).
    Copies(super::chosen_copies::Source),
    /// Makes that many of this token instead of the tokens with one of these types
    /// ([`Rewrite::CreateInstead`]).
    CreateInstead(AddedToken, Types),
}

impl Change {
    /// `n` rewritten, or [`Full`] when the result does not fit in the layout.
    pub(in crate::replacement) fn apply<N: UnsignedNumber>(self, n: N) -> Result<N, Full> {
        match self {
            Change::Multiply(m) | Change::MultiplyOf(m, _) => {
                n.checked_mul(m.into()).ok_or(Full::here())
            }
            Change::Plus(m) => n.checked_add(m.into()).ok_or(Full::here()),
            Change::Minus(m) => Ok(n.saturating_sub(m.into())),
            Change::Halve => N::try_from_u64(n.to_u64() / 2).ok_or(Full::here()),
            Change::One => Ok(N::ONE),
            Change::TransformAndSetLife(_)
            | Change::DrawInstead
            | Change::LoseThatMuchLife
            | Change::GainNoLife
            | Change::GainThatMuchLife
            | Change::PlusToken(_)
            | Change::PlusEach(_)
            | Change::Replace(..)
            | Change::Instead(_)
            | Change::Copies(_)
            | Change::CreateInstead(..) => Ok(n),
        }
    }

    /// The change a rewrite of a number makes, if it is one.
    pub(in crate::replacement) fn of(rewrite: Rewrite) -> Option<Change> {
        match rewrite {
            Rewrite::Multiply(n) => Some(Change::Multiply(n)),
            Rewrite::Plus(n) => Some(Change::Plus(n)),
            Rewrite::LoseThatMuchLife => Some(Change::LoseThatMuchLife),
            Rewrite::GainNoLife => Some(Change::GainNoLife),
            Rewrite::GainThatMuchLife => Some(Change::GainThatMuchLife),
            Rewrite::DrawInstead => Some(Change::DrawInstead),
            Rewrite::HalveRoundedDown => Some(Change::Halve),
            Rewrite::Minus(n) => Some(Change::Minus(n)),
            Rewrite::OneThenChangeRule => Some(Change::One),
            Rewrite::PlusToken(token) | Rewrite::PlusTokenTo(_, token) => {
                Some(Change::PlusToken(token))
            }
            Rewrite::MayCreateInstead(tokens) => Some(Change::Instead(tokens)),
            Rewrite::PlusTokenEach(token) => Some(Change::PlusEach(token)),
            Rewrite::PlusAmount(_)
            | Rewrite::AtLeast(_)
            | Rewrite::None
            | Rewrite::ToZone(_)
            | Rewrite::ToZoneWithCounter(..)
            | Rewrite::ToZoneWithCounters(..)
            | Rewrite::ExileLinked
            | Rewrite::ExileThenTrigger(_)
            | Rewrite::ExileUntilNextEndStep(_)
            | Rewrite::EntersTapped
            | Rewrite::EntersTappedAndAttacking
            | Rewrite::EntersUntapped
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
            | Rewrite::AttachToChosenPlayer
            | Rewrite::BecomeCopyOf { .. }
            // Read with the subtypes or types it replaces ([`super::counted`]).
            | Rewrite::CreateInstead(_)
            | Rewrite::ReplaceWithTokens(_)
            | Rewrite::EntersWithChoiceOfCounters(_)
            | Rewrite::EntersWithChosenCounters { .. }
            | Rewrite::EntersWithCounterChoice { .. }
            | Rewrite::ScryFirst(_)
            | Rewrite::ExploreTwice
            | Rewrite::DrawFirst(_)
            | Rewrite::NoteLifeTotal
            | Rewrite::PayLifeAsEnters
            | Rewrite::PayLifeAsEntersUpTo(_)
            | Rewrite::LoseLifeAsEnters(_)
            | Rewrite::ExileSourceAndSetLife(_)
            | Rewrite::TransformAndSetLifeOrLose(_)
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
            | Rewrite::RevealOrControlCounter { .. }
            | Rewrite::EntersTappedUnlessRevealOrControl(_)
            | Rewrite::EntersTappedUnlessReveal(_)
            | Rewrite::ReturnToBattlefield
            | Rewrite::EntersTappedUnlessPayLife(_)
            | Rewrite::EnterTappedForCounters(..)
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
            | Rewrite::Madness
            | Rewrite::RevealAndPutOnBottom
            | Rewrite::RevealAndShuffleIntoLibrary
            | Rewrite::ShuffleIntoLibrary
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
            | Rewrite::PreventCounted(_)
            | Rewrite::PreventCountedPerSource(_)
            | Rewrite::MayPreventCounted(_)
            | Rewrite::PreventAllBut(_)
            | Rewrite::PreventAllIfAtMost(_)
            | Rewrite::AtMost(_)
            | Rewrite::DealtToSourceController
            | Rewrite::PreventAllIfSharesColor
            | Rewrite::CreateUnder(_)
            | Rewrite::EnterAsCopyOf(_)
            | Rewrite::DamageLifeFloor(_)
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
            | Rewrite::FirstTokensAsChosenCopies(_)
            | Rewrite::MayCreateCopiesOf(_) => None,
        }
    }
}
