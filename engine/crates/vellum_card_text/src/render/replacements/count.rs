//! How a replacement of a number of tokens or counters rewrites it.

use crate::continuous::Rewrite;
use crate::effect::Players;
use crate::render::Ctx;
use crate::render::words::number;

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
    #[allow(clippy::too_many_lines)] // One exhaustive match, a line per rewrite.
    pub(in crate::render) fn of(rewrite: Rewrite) -> Count {
        match rewrite {
            Rewrite::Multiply(n) => Count::Multiply(n),
            Rewrite::Plus(n) => Count::Plus(n),
            Rewrite::Minus(n) => Count::Minus(n),
            Rewrite::HalveRoundedDown => Count::Half,
            Rewrite::OneThenChangeRule
            | Rewrite::PlusAmount(_)
            | Rewrite::AtLeast(_)
            | Rewrite::PreventCounted(_)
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
            | Rewrite::LoseThatMuchLife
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
            | Rewrite::EntersWithCountersAs(..)
            | Rewrite::MaySkipTurnToUntap
            | Rewrite::SkipExtraTurn
            | Rewrite::ExileAndTakeTurn
            | Rewrite::RemoveCounterToUntap(_)
            | Rewrite::Instead
            | Rewrite::MayInstead
            | Rewrite::ToLibraryBottom
            | Rewrite::Also
            | Rewrite::Dredge(_)
            | Rewrite::Choose(..)
            | Rewrite::ChooseRandomNumber { .. }
            | Rewrite::Madness
            | Rewrite::DealtTo(_)
            | Rewrite::RedirectNext { .. }
            | Rewrite::PreventAll
            | Rewrite::PreventAndAddCounters(_)
            | Rewrite::PreventAndPutCounter(_)
            | Rewrite::PreventAndRemoveOneCounter(_)
            | Rewrite::PreventAlwaysAndRemoveOneCounter(_)
            | Rewrite::InsteadDamagedPlayerMills
            | Rewrite::PreventAndRemoveCounters(..)
            | Rewrite::PreventAndRemoveUpTo(_)
            | Rewrite::PreventAndTrigger(_)
            | Rewrite::PreventAndMill(_)
            | Rewrite::MayCreateInstead(_)
            | Rewrite::CreateInstead(_)
            | Rewrite::PreventAndMillTimes { .. }
            | Rewrite::PreventAndBothDrawHalf
            | Rewrite::PreventAndSourceControllerDraws
            | Rewrite::Regenerate
            | Rewrite::PreventHalfRoundedUp
            | Rewrite::PreventAndExileTop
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

impl Ctx {
    /// "If an effect would create one or more tokens under [players'] control, it creates
    /// [count] instead."
    pub(super) fn replaced_tokens(&mut self, players: Players, count: Count) -> String {
        let under = match players {
            Players::You => "your".to_owned(),
            Players::EachOpponent => "an opponent's".to_owned(),
            Players::EachPlayer => "a player's".to_owned(),
            players @ (Players::Target(_)
            | Players::ControllerOf(_)
            | Players::OwnerOf(_)
            | Players::Enchanted
            | Players::DefendingPlayer
            | Players::GiftRecipient
            | Players::Chosen
            | Players::MostLife
            | Players::Who(..)
            | Players::ThatPlayer
            | Players::SubgameNonwinners
            | Players::Unable
            | Players::OpponentsUnable
            | Players::SacrificedThisWay
            | Players::LostLifeThisTurn
            | Players::TargetOrController(_)
            | Players::DamagedThisWay
            | Players::Unpaid
            | Players::DidntDiscard(_)
            | Players::DealtCombatDamageByThisThisTurn
            | Players::AttackedByThisTurn(_)
            | Players::OpponentsWhoAttackedYou
            | Players::OpponentsWho(_)
            | Players::OpponentsControllingMore(_)
            | Players::EachOther(_)) => format!("{}'s", self.player(players)),
        };
        let many = match count {
            Count::Multiply(2) => "twice that many of those tokens".to_owned(),
            Count::Multiply(n) => format!("{} times that many of those tokens", number(n)),
            Count::Plus(1) => "those tokens plus an additional token".to_owned(),
            Count::Plus(n) => format!("that many tokens plus {}", number(n)),
            Count::Half => "half that many of those tokens, rounded down,".to_owned(),
            Count::Minus(n) => format!("that many tokens minus {}", number(n)),
        };
        format!(
            "if an effect would create one or more tokens under {under} control, it creates {many} \
             instead"
        )
    }
}
