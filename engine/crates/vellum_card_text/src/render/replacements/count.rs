//! How a replacement of a number of tokens or counters rewrites it.

use crate::continuous::{Replaced, Rewrite};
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
            | Rewrite::PreventCountedPerSource(_)
            | Rewrite::MayPreventCounted(_)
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
            | Rewrite::AttachToChosenPlayer
            | Rewrite::BecomeCopyOf { .. }
            | Rewrite::ScryFirst(_)
            | Rewrite::ExploreTwice
            | Rewrite::DrawFirst(_)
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
            | Rewrite::EnterAsCopyOf(_)
            | Rewrite::DamageLifeFloor(_)
            | Rewrite::AsCounters(_)
            | Rewrite::AsCountersOnThis(_)
            | Rewrite::SearchTop(_)
            | Rewrite::MayRevealToLibraryTop
            | Rewrite::EffectDiscardToTop
            | Rewrite::EntersUnless { .. }
            | Rewrite::SacrificeAllFirst(_)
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
            | Rewrite::FirstTokensAsChosenCopies(_)
            | Rewrite::MayCreateCopiesOf(_) => Count::Plus(0),
        }
    }
}

impl Ctx {
    /// A replacement of how many tokens are created or counters are put.
    pub(in crate::render) fn replaced_number(
        &mut self,
        replaces: Replaced,
        count: Count,
    ) -> String {
        match replaces {
            Replaced::Tokens { players, .. } => self.replaced_tokens(players, count),
            Replaced::Counters {
                objects,
                kind,
                only_effects,
                by,
                players,
            } => self.replaced_counters(objects, kind, only_effects, [by, players], count),
            Replaced::None
            | Replaced::TokensOfSubtype { .. }
            | Replaced::TokensOfSubtypes(_)
            | Replaced::ModularCounters(_)
            | Replaced::CounteredByYou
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
            | Replaced::BeginStep(_)
            | Replaced::BeginTurn
            | Replaced::BeginExtraTurn(_)
            | Replaced::ThisUntapsInUntapStep
            | Replaced::UntapsInUntapStep(_)
            | Replaced::Damage(_)
            | Replaced::DamageTo(_)
            | Replaced::Mill(_)
            | Replaced::GainLifeByOwnSpellOrAbility
            | Replaced::GainLife(_)
            | Replaced::LosingGame(_)
            | Replaced::LifeReducedToZeroOrLess
            | Replaced::LoseLife(_)
            | Replaced::RadiationLoss
            | Replaced::CoinFlips { .. }
            | Replaced::Explore(_)
            | Replaced::Connive(_)
            | Replaced::AllLoyaltyFromDamage(_)
            | Replaced::Proliferate(_)
            | Replaced::Surveil(_)
            | Replaced::Scry(_)
            | Replaced::SearchLibrary(_)
            | Replaced::VillainousChoice(_)
            | Replaced::CopySpell(_)
            | Replaced::RollDie(_)
            | Replaced::DamageToThis
            | Replaced::NoncombatDamageToThis => String::new(),
        }
    }

    /// "If an effect would create one or more tokens under [players'] control, it creates
    /// [count] instead."
    pub(super) fn replaced_tokens(&mut self, players: Players, count: Count) -> String {
        let under = match players {
            Players::You => "your".to_owned(),
            Players::EachOpponent => "an opponent's".to_owned(),
            Players::EachPlayer => "a player's".to_owned(),
            players @ (Players::Target(_)
            | Players::YouAndTarget(_)
            | Players::ControllerOf(_)
            | Players::OpponentsOfController(_)
            | Players::OwnerOf(_)
            | Players::Enchanted
            | Players::DefendingPlayer
            | Players::ModeChooser
            | Players::GiftRecipient
            | Players::Chosen
            | Players::MostLife
            | Players::NotedInDraft(_)
            | Players::LeastLife
            | Players::EachTeammate
            | Players::Who(..)
            | Players::ThatPlayer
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
