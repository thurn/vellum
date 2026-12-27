//! How a replacement of a number of tokens or counters rewrites it.

use crate::continuous::Rewrite;

/// How a replacement of a number of tokens or counters rewrites it.
#[derive(Clone, Copy)]
pub(in crate::render) enum Count {
    Multiply(u8),
    Plus(u8),
    Minus(u8),
    /// Half as many, rounded down.
    Half,
}

impl Count {
    /// The count `rewrite` makes: a `Plus` of 0 for a rewrite of no number, which no caller
    /// passes.
    pub(in crate::render) fn of(rewrite: Rewrite) -> Count {
        match rewrite {
            Rewrite::Multiply(n) => Count::Multiply(n),
            Rewrite::Plus(n) => Count::Plus(n),
            Rewrite::Minus(n) => Count::Minus(n),
            Rewrite::HalveRoundedDown => Count::Half,
            Rewrite::OneThenChangeRule
            | Rewrite::PlusAmount(_)
            | Rewrite::AtLeast(_)
            | Rewrite::None
            | Rewrite::ToZone(_)
            | Rewrite::ToZoneWithCounter(..)
            | Rewrite::ToZoneWithCounters(..)
            | Rewrite::ExileLinked
            | Rewrite::EntersTapped
            | Rewrite::EntersUntapped
            | Rewrite::PlusToken(_)
            | Rewrite::PlusTokenTo(..)
            | Rewrite::PlusTokenEach(_)
            | Rewrite::ReplaceWithTokens(_)
            | Rewrite::EntersWithChoiceOfCounters(_)
            | Rewrite::EntersWithCounterChoice { .. }
            | Rewrite::WinFlips
            | Rewrite::ExtraDieIgnoreLowest
            | Rewrite::AttachToChosenPlayer
            | Rewrite::BecomeCopyOf { .. }
            | Rewrite::ScryFirst(_)
            | Rewrite::NoteLifeTotal
            | Rewrite::ExileSourceAndSetLife(_)
            | Rewrite::TransformAndSetLifeOrLose(_)
            | Rewrite::EntersPrepared
            | Rewrite::BecomesDay
            | Rewrite::Sunburst
            | Rewrite::Compleated
            | Rewrite::EntersTappedUnlessFewLands(_)
            | Rewrite::EntersTappedUnlessYouControl(..)
            | Rewrite::EntersTappedUnlessPayLife(_)
            | Rewrite::RevealOrControlCounter { .. }
            | Rewrite::EntersTappedUnlessRevealOrControl(_)
            | Rewrite::EntersTappedUnlessReveal(_)
            | Rewrite::ReturnToBattlefield
            | Rewrite::EntersWithCounters(..)
            | Rewrite::MaySkipTurnToUntap
            | Rewrite::RemoveCounterToUntap(_)
            | Rewrite::Instead
            | Rewrite::Also
            | Rewrite::Dredge(_)
            | Rewrite::Choose(..)
            | Rewrite::ChooseRandomNumber { .. }
            | Rewrite::Madness
            | Rewrite::DealtTo(_)
            | Rewrite::PreventAll
            | Rewrite::PreventAndAddCounters(_)
            | Rewrite::PreventAndPutCounter(_)
            | Rewrite::PreventAndRemoveOneCounter(_)
            | Rewrite::PreventAndRemoveCounters(..)
            | Rewrite::PreventAndTrigger(_)
            | Rewrite::PreventAndMill(_)
            | Rewrite::MayCreateInstead(_)
            | Rewrite::CreateInstead(_)
            | Rewrite::PreventAndMillTimes { .. }
            | Rewrite::PreventAndBothDrawHalf
            | Rewrite::LeaveOneLoyalty
            | Rewrite::Prevent(_)
            | Rewrite::PreventAllBut(_)
            | Rewrite::CreateUnder(_)
            | Rewrite::EnterAsCopyOf(_)
            | Rewrite::DamageLifeFloor(_)
            | Rewrite::AsCounters(_)
            | Rewrite::SearchTop(_)
            | Rewrite::MayRevealToLibraryTop
            | Rewrite::EntersUnless { .. }
            | Rewrite::ForEach { .. }
            | Rewrite::Tribute(_)
            | Rewrite::EntersUnderChosenOpponent
            | Rewrite::ChoosePermanent { .. }
            | Rewrite::PutCounterOnControlled { .. }
            | Rewrite::LookAtHand(_)
            | Rewrite::NameFromHands(..)
            | Rewrite::MayAddCounter { .. }
            | Rewrite::EntersAsForm(_)
            | Rewrite::EnterAsCopy { .. }
            | Rewrite::EnterAsCopyWithCounter { .. }
            | Rewrite::EnterAsCopyWithCounters { .. }
            | Rewrite::RevealAndShuffleIntoLibrary
            | Rewrite::MayCreateCopiesOf(_) => Count::Plus(0),
        }
    }
}
