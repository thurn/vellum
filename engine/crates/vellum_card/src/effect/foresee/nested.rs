//! Which kind each instruction of the enums that [`Effect`] opens is to
//! [`Condition::WouldDestroy`].

use super::Foreseen;
use crate::effect::{
    AnteEffect, Bring, ChoiceEffect, CombatEffect, DesignationEffect, FaceDownEffect, KeepEffect,
    KeywordEffect, ManaGain, NextSpellEffect, NextTime, PlayersEffect, StackEffect,
};
#[cfg(doc)]
use crate::effect::{Condition, Effect};

impl KeywordEffect {
    /// Which kind of instruction this is ([`Effect::foresee`]).
    #[allow(clippy::too_many_lines, reason = "one exhaustive match")]
    pub(super) const fn foresee(&self) -> Foreseen {
        match self {
            KeywordEffect::DestroyThenDamageByPower { .. } => Foreseen::Destroys,
            KeywordEffect::NextTime(next) => next.foresee(),
            KeywordEffect::Ante(effect) => effect.foresee(),
            KeywordEffect::Players(effect) => effect.foresee(),
            KeywordEffect::FaceDown(effect) => effect.foresee(),
            KeywordEffect::Combat(effect) => effect.foresee(),
            KeywordEffect::NextSpell(effect) => effect.foresee(),
            KeywordEffect::Designation(effect) => effect.foresee(),
            // A player chooses, or it reads or shows a hidden card.
            KeywordEffect::DiscardSharingNames { .. }
            | KeywordEffect::ManaOfMilledSymbols(_)
            | KeywordEffect::Bolster { .. }
            | KeywordEffect::CumulativeUpkeepAction(_)
            | KeywordEffect::Connive { .. }
            | KeywordEffect::Recruit { .. }
            | KeywordEffect::Learn(_)
            | KeywordEffect::Clash { .. }
            | KeywordEffect::Fabricate { .. }
            | KeywordEffect::Endure { .. }
            | KeywordEffect::Exploit
            | KeywordEffect::Populate { .. }
            | KeywordEffect::PopulateArriving { .. }
            | KeywordEffect::CreateAttached { .. }
            | KeywordEffect::Echo
            | KeywordEffect::Recover
            | KeywordEffect::Pair { .. }
            | KeywordEffect::Champion { .. }
            | KeywordEffect::Blight { .. }
            | KeywordEffect::DigBothAndFight { .. }
            | KeywordEffect::Behold { .. }
            | KeywordEffect::CollectEvidenceX(_)
            | KeywordEffect::ExileAndCollectEvidence { .. }
            | KeywordEffect::WishUnrevealed { .. }
            | KeywordEffect::Cipher
            | KeywordEffect::Myriad
            | KeywordEffect::Mobilize { .. }
            | KeywordEffect::AuraSwap
            | KeywordEffect::EmpowerJace(_)
            | KeywordEffect::CopyEachAndOfferCast(_)
            | KeywordEffect::ChooseSector
            | KeywordEffect::LookAgainForLife { .. }
            | KeywordEffect::MillUntil { .. }
            | KeywordEffect::PutFromOutsideUnrevealed { .. }
            // Chance decides.
            | KeywordEffect::DoublingFlips { .. }
            | KeywordEffect::ShuffleIntoTop { .. }
            | KeywordEffect::BuryThoseRestOnTop { .. }
            | KeywordEffect::ChaosEnsues
            | KeywordEffect::ChooseRandomNumber { .. }
            | KeywordEffect::ModifyAtRandom(_) => Foreseen::Skipped,
            KeywordEffect::PairedWith(_)
            | KeywordEffect::CopyKeywordCounters { .. }
            | KeywordEffect::IgnoreThis
            | KeywordEffect::MayPayToEnd(_)
            | KeywordEffect::RemoveAllBut { .. }
            | KeywordEffect::Incubate { .. }
            | KeywordEffect::Investigate { .. }
            | KeywordEffect::InvestigateTimes { .. }
            | KeywordEffect::RepeatDamageWatch(..)
            | KeywordEffect::DelayForCountersPut(_)
            | KeywordEffect::Harness
            | KeywordEffect::GainSuspend(_)
            | KeywordEffect::GainInExile(_)
            | KeywordEffect::GrantSpellAbility(_)
            | KeywordEffect::LinkExiled { .. }
            | KeywordEffect::MoveAllCounters { .. }
            | KeywordEffect::MoveAllCountersOfKind { .. }
            | KeywordEffect::MoveCounters { .. }
            | KeywordEffect::CantBeCountered(_)
            | KeywordEffect::MayPlaneswalk(_)
            | KeywordEffect::NextResolveToHand { .. }
            | KeywordEffect::ExtraTurn(_)
            | KeywordEffect::ChangeLoyalty(_)
            | KeywordEffect::FightPairedTokens { .. }
            | KeywordEffect::Haunt
            | KeywordEffect::NoteManaSpent
            | KeywordEffect::NoteManaAmountSpent
            | KeywordEffect::ReflectPrevented
            | KeywordEffect::ExileAndGrantCombatCast { .. }
            | KeywordEffect::Paradigm
            | KeywordEffect::RememberSacrificedOnSpell
            | KeywordEffect::NoteNumberOnSpell(_)
            | KeywordEffect::Convert(_)
            | KeywordEffect::ExileOnResolve(_)
            | KeywordEffect::ReturnConverted(_)
            | KeywordEffect::PhaseIn(_)
            | KeywordEffect::PhaseOutUntilVisitRoll { .. }
            | KeywordEffect::PhaseSwap { .. }
            | KeywordEffect::RememberPlayer { .. }
            | KeywordEffect::CombatOnly(_)
            | KeywordEffect::RollPlanarDie
            | KeywordEffect::ExcessToController { .. } => Foreseen::CarriedOut,
        }
    }
}

impl NextTime {
    /// Which kind of instruction this is ([`Effect::foresee`]).
    pub(super) const fn foresee(&self) -> Foreseen {
        match self {
            NextTime::SkipUntapStep(_)
            | NextTime::SkipDrawStep(_)
            | NextTime::SkipPhase(..)
            | NextTime::SkipPhaseThisTurn(..)
            | NextTime::SkipUntaps { .. }
            | NextTime::SkipTurn(_)
            | NextTime::AdaptAsBare(_)
            | NextTime::ReturnAsYouUntap(_)
            | NextTime::TapAndSkipUntapOf { .. }
            | NextTime::SkipUntapOf { .. }
            | NextTime::KeepTapped(..)
            | NextTime::KeepAllTapped(..)
            | NextTime::SurviveDestruction(_)
            | NextTime::LoseGame { .. } => Foreseen::CarriedOut,
        }
    }
}

impl AnteEffect {
    /// Which kind of instruction this is ([`Effect::foresee`]).
    pub(super) const fn foresee(&self) -> Foreseen {
        match self {
            // The top card of a library is hidden.
            AnteEffect::ExchangeWithLibraryTop(_) => Foreseen::Skipped,
            AnteEffect::Ante(_)
            | AnteEffect::ReturnFromAnte { .. }
            | AnteEffect::BecomeOwner { .. }
            | AnteEffect::ExchangeOwnership { .. } => Foreseen::CarriedOut,
        }
    }
}

impl PlayersEffect {
    /// Which kind of instruction this is ([`Effect::foresee`]).
    pub(super) const fn foresee(&self) -> Foreseen {
        match self {
            // A player chooses, or it reads a hidden card.
            PlayersEffect::ReorderGraveyard(_)
            | PlayersEffect::PayLifeInTurns(_)
            | PlayersEffect::PayManaInTurns(_)
            | PlayersEffect::KeepInHandShuffleRest { .. }
            | PlayersEffect::ExileOpponentTopFaceDown(_)
            | PlayersEffect::ActivateManaAbilityOfEach { .. }
            | PlayersEffect::ReorderGraveyardAtRandom(_) => Foreseen::Skipped,
            PlayersEffect::LoseUnspentMana(_) | PlayersEffect::TakeUnspentMana(_) => {
                Foreseen::CarriedOut
            }
        }
    }
}

impl FaceDownEffect {
    /// Which kind of instruction this is ([`Effect::foresee`]).
    pub(super) const fn foresee(&self) -> Foreseen {
        match self {
            // They shuffle, or a player chooses.
            FaceDownEffect::CloakShuffled(_)
            | FaceDownEffect::CloakShuffledTapped(_)
            | FaceDownEffect::ManifestShuffled(_)
            | FaceDownEffect::MayCastCopyWithNotedName => Foreseen::Skipped,
            FaceDownEffect::ExileFaceDown(_)
            | FaceDownEffect::ExileFaceDownLinked(_)
            | FaceDownEffect::ExileFaceDownSeenBy { .. }
            | FaceDownEffect::ExileFaceDownLinkedSeenBy { .. }
            | FaceDownEffect::ReturnFaceDown(_)
            | FaceDownEffect::ReturnFaceDownUnder(..)
            | FaceDownEffect::ReturnFaceDownTappedAs(..)
            | FaceDownEffect::PutFaceDownWithNotedName { .. }
            | FaceDownEffect::ReturnFaceDownLand { .. }
            | FaceDownEffect::TurnFaceDownAs(..) => Foreseen::CarriedOut,
        }
    }
}

impl CombatEffect {
    /// Which kind of instruction this is ([`Effect::foresee`]).
    pub(super) const fn foresee(&self) -> Foreseen {
        match self {
            // A player chooses.
            CombatEffect::MoveBlocker { .. }
            | CombatEffect::MayMoveBlocker { .. }
            | CombatEffect::BecomeAttacking { .. }
            | CombatEffect::ReselectAttackTarget { .. }
            | CombatEffect::ReselectAttackedPlayer(_)
            | CombatEffect::MoveAttackers { .. } => Foreseen::Skipped,
            CombatEffect::RemoveFromCombat(_)
            | CombatEffect::RemoveFromCombatUnblocking(_)
            | CombatEffect::SwapWhatTheyBlock(_)
            | CombatEffect::ExchangeBlockers(_)
            | CombatEffect::EndCombatPhase
            | CombatEffect::PhasesAfterFirst(_)
            | CombatEffect::AttackAfterControl { .. } => Foreseen::CarriedOut,
        }
    }
}

impl NextSpellEffect {
    /// Which kind of instruction this is ([`Effect::foresee`]).
    pub(super) const fn foresee(&self) -> Foreseen {
        match self {
            NextSpellEffect::NextSpellCantBeCountered(_)
            | NextSpellEffect::NextSpellHas(..)
            | NextSpellEffect::NextSpellCostsLess(..)
            | NextSpellEffect::NextSpellMayFlash(_)
            | NextSpellEffect::NextSpellFree(..)
            | NextSpellEffect::NextSpellHasStorm(..)
            | NextSpellEffect::NextSpellReduction(_)
            | NextSpellEffect::NextSpellLifeCost
            | NextSpellEffect::NextSpellCascade(_)
            | NextSpellEffect::NextCascadeFor(_) => Foreseen::CarriedOut,
        }
    }
}

impl DesignationEffect {
    /// Which kind of instruction this is ([`Effect::foresee`]).
    pub(super) const fn foresee(&self) -> Foreseen {
        match self {
            DesignationEffect::Detain(_)
            | DesignationEffect::BecomeRenowned(_)
            | DesignationEffect::BecomeSaddled(_)
            | DesignationEffect::Suspect(_)
            | DesignationEffect::Unsuspect(_)
            | DesignationEffect::Ungoad(_)
            | DesignationEffect::GoadNamedHere => Foreseen::CarriedOut,
        }
    }
}

impl ChoiceEffect {
    /// Which kind of instruction this is ([`Effect::foresee`]). Those that may
    /// destroy, such as [`ChoiceEffect::SeparatePermanents`], do so only after a choice.
    #[allow(clippy::too_many_lines, reason = "one exhaustive match")]
    pub(super) const fn foresee(&self) -> Foreseen {
        match self {
            // Each asks a player, uses chance or reads a hidden card.
            ChoiceEffect::RememberOpponentSecretly
            | ChoiceEffect::ChooseSecretly { .. }
            | ChoiceEffect::ChooseForEachPlayer { .. }
            | ChoiceEffect::ChooseOneForEachPlayer { .. }
            | ChoiceEffect::ChooseCardInEachGraveyard { .. }
            | ChoiceEffect::ChooseOwnedFrom { .. }
            | ChoiceEffect::ChooseUntilUnpaid { .. }
            | ChoiceEffect::CreateOneOf { .. }
            | ChoiceEffect::OneOfBy { .. }
            | ChoiceEffect::ModifyOneOf { .. }
            | ChoiceEffect::ReturnEitherFace(_)
            | ChoiceEffect::ReturnOneOf { .. }
            | ChoiceEffect::ReturnByPermanentType { .. }
            | ChoiceEffect::ReturnWithinPower { .. }
            | ChoiceEffect::NoteUnnotedCreatureType
            | ChoiceEffect::NoteUnnotedTypeOf(_)
            | ChoiceEffect::Counters(_)
            | ChoiceEffect::SeparatePermanents { .. }
            | ChoiceEffect::SeparatePermanentsRandom { .. }
            | ChoiceEffect::ModifyInChosenOrder { .. }
            | ChoiceEffect::LeftRight(_)
            | ChoiceEffect::ControlAtRandom(_)
            | ChoiceEffect::ChooseForManaValue(_)
            | ChoiceEffect::OpponentAtRandom { .. }
            | ChoiceEffect::OtherOpponentAtRandom
            | ChoiceEffect::PlayerAtRandom
            | ChoiceEffect::AddOneCounterEach(_)
            | ChoiceEffect::ChooseWithMostLife(_)
            | ChoiceEffect::RotateNonlands(_)
            | ChoiceEffect::DistributeControlToOpponents(_)
            | ChoiceEffect::SeparateObjects { .. }
            | ChoiceEffect::ChooseLandOrNonlandOpponentGuesses
            | ChoiceEffect::GuessChosenManaValue { .. }
            | ChoiceEffect::GuessAbove { .. }
            | ChoiceEffect::GuessUnused { .. }
            | ChoiceEffect::ChooseLandOrNonlandRevealUntil
            | ChoiceEffect::ChooseLandOrNonlandRevealUntilAnyOrder
            | ChoiceEffect::EachPlayerChoosesCreatureType { .. }
            | ChoiceEffect::EachPlayerChoosesCreatureTypeSparing { .. }
            | ChoiceEffect::EachPlayerSecretlyChoosesNumber
            | ChoiceEffect::EachPlayerRevealsSecretNumber
            | ChoiceEffect::ChooseUnchosenCardCopy(_)
            | ChoiceEffect::FlipCoinsRange(_)
            | ChoiceEffect::ChooseColors
            | ChoiceEffect::FlipUntilLoss
            | ChoiceEffect::FlipCoinForEach { .. }
            | ChoiceEffect::FlipCoinEachPlayer { .. }
            | ChoiceEffect::FlipForOpponents { .. }
            | ChoiceEffect::RollGroup(_)
            | ChoiceEffect::ResultTable(_)
            | ChoiceEffect::RollToVisit(_)
            | ChoiceEffect::ChooseLetter(_)
            | ChoiceEffect::ClaimPrize(_)
            | ChoiceEffect::StoreRollResults { .. }
            | ChoiceEffect::RerollStoredResults(_)
            | ChoiceEffect::PlaceSticker { .. }
            | ChoiceEffect::ChooseAcrossPlayers { .. }
            | ChoiceEffect::AssignPair { .. }
            | ChoiceEffect::FlipPair { .. }
            | ChoiceEffect::KeepInGraveyardExileRest { .. }
            | ChoiceEffect::ExileOneOfOwn { .. }
            | ChoiceEffect::CopyLandsOfChosenType { .. }
            | ChoiceEffect::PutTappedFromEither { .. }
            | ChoiceEffect::RevealForDestroyed { .. }
            | ChoiceEffect::Linked(_)
            | ChoiceEffect::SacrificeByFilters { .. }
            | ChoiceEffect::PayItsManaCostOrSacrifice { .. }
            | ChoiceEffect::PayItsReducedManaCostOrSacrifice { .. }
            | ChoiceEffect::ChooseByTypeSacrificeRest { .. }
            | ChoiceEffect::SacrificeInChosenOrder { .. }
            | ChoiceEffect::DealDividedDamage { .. }
            | ChoiceEffect::DealDamageToCreatureOrPlayer { .. }
            | ChoiceEffect::DealHalfOfSpellsDamage { .. }
            | ChoiceEffect::ChooseSource(_)
            | ChoiceEffect::MayRevealAnyNumberFromHand { .. }
            | ChoiceEffect::RevealHandAndTopChooseBottom { .. }
            | ChoiceEffect::BalanceToFewest
            | ChoiceEffect::AddManaCostOf(_)
            | ChoiceEffect::FlipUntilAllHeads { .. }
            | ChoiceEffect::RevealUntilCapped(_)
            | ChoiceEffect::RevealUntilMatches { .. }
            | ChoiceEffect::GreatestExiledTakesExtraTurn
            | ChoiceEffect::DraftExiled { .. }
            | ChoiceEffect::ChooseOneOfEach { .. }
            | ChoiceEffect::EachPlayerChoosesOneOfEach { .. }
            | ChoiceEffect::SeparateEachChosenByOpponent { .. }
            | ChoiceEffect::NameCardOpponentGuessesInHand { .. }
            | ChoiceEffect::FlipUntilLossOrStop { .. }
            | ChoiceEffect::BidLife
            | ChoiceEffect::BidLifeBetween { .. }
            | ChoiceEffect::Vote { .. }
            | ChoiceEffect::ForEachVote { .. }
            | ChoiceEffect::SecretVote { .. }
            | ChoiceEffect::VoteForOne { .. }
            | ChoiceEffect::VoteForCards { .. }
            | ChoiceEffect::SecretCreatureVote
            | ChoiceEffect::SecretPlayerVote { .. }
            | ChoiceEffect::SecretVoteForPlayers { .. }
            | ChoiceEffect::SecretVoteForCreatures { .. }
            | ChoiceEffect::SecretBinary { .. }
            | ChoiceEffect::RedistributeLifeTotals
            | ChoiceEffect::AlternateExileFromHand { .. }
            | ChoiceEffect::KeepAmountSacrificeRest { .. }
            | ChoiceEffect::KeepInHandDiscardRest { .. }
            | ChoiceEffect::ExchangeChosenControl { .. }
            | ChoiceEffect::CreateCopiesForControllers { .. }
            | ChoiceEffect::CreateCopyOfOne { .. }
            | ChoiceEffect::ExilePiles { .. }
            | ChoiceEffect::MayCopyCardThatLeft { .. }
            | ChoiceEffect::ExileThroughValue { .. }
            | ChoiceEffect::CastWithinOrHand { .. }
            | ChoiceEffect::DistinctByOpponents(_)
            | ChoiceEffect::DistinctByOpponentsAmong { .. }
            | ChoiceEffect::EachChoosesUnchosenOfOthers(_)
            | ChoiceEffect::EachChoosesCreatureTypeThenCards
            | ChoiceEffect::EachChoosesOwn { .. }
            | ChoiceEffect::EachMayChoosePermanent(_)
            | ChoiceEffect::PhaseOutUnchosen { .. }
            | ChoiceEffect::ChoosePermanentColorForMana(_)
            | ChoiceEffect::ExilePair(..)
            | ChoiceEffect::DiscardOrSacrifice { .. }
            | ChoiceEffect::SacrificeFromHitThenReveal
            | ChoiceEffect::ChooseParty(_)
            | ChoiceEffect::KeepSharingWithChosen
            | ChoiceEffect::LookThenOffer { .. }
            | ChoiceEffect::CastCounteredInExile
            | ChoiceEffect::TemptWithTokens { .. }
            | ChoiceEffect::OpponentsBidForExiled { .. }
            | ChoiceEffect::Joint(_)
            | ChoiceEffect::WithOpponent { .. }
            | ChoiceEffect::OfferTokensTogether { .. }
            | ChoiceEffect::JoinMana { .. }
            | ChoiceEffect::SecretNumbers { .. }
            | ChoiceEffect::SecretSelections { .. }
            | ChoiceEffect::SecretCreaturePair
            | ChoiceEffect::CollectOptions { .. }
            | ChoiceEffect::AttachToEach { .. }
            | ChoiceEffect::UnlessSacrifices { .. }
            | ChoiceEffect::ControllersMayHaveYouDraw { .. }
            | ChoiceEffect::EachTakesFromRight { .. }
            | ChoiceEffect::SecretNumbersKept { .. }
            | ChoiceEffect::ClaimFromNext { .. }
            | ChoiceEffect::EachChoosesByType { .. } => Foreseen::Skipped,
        }
    }
}

impl StackEffect {
    /// Which kind of instruction this is ([`Effect::foresee`]). All of them act on
    /// spells, and [`Effect::asks`] says that they may ask.
    pub(super) const fn foresee(&self) -> Foreseen {
        match self {
            StackEffect::Ward
            | StackEffect::ChangeTargets { .. }
            | StackEffect::GainControl { .. }
            | StackEffect::GainsRebound(_)
            | StackEffect::PlotAsResolves(_)
            | StackEffect::ExileAndReturnAtEndStep(_)
            | StackEffect::ExileOnResolveWith(..)
            | StackEffect::SuspendAsResolves(..)
            | StackEffect::MayExileLinkedAsResolves(_)
            | StackEffect::CopyTargeting { .. }
            | StackEffect::CopyForEachLegal { .. }
            | StackEffect::CopyForEachPermanentOrPlayer(_)
            | StackEffect::CopyControlledExceptSelf
            | StackEffect::ExileOtherSpellsAndCounterAbilities
            | StackEffect::DoubleX(_)
            | StackEffect::SetX { .. }
            | StackEffect::CounterOpponentsUnlessPaid(_)
            | StackEffect::CounterOpposingEntries
            | StackEffect::CounterAbilities(_)
            | StackEffect::CounterThenMayCopy { .. }
            | StackEffect::CounterToLibraryEnd(_)
            | StackEffect::CounterToLibraryBottom(_)
            | StackEffect::CounterOntoBattlefield(..)
            | StackEffect::CopyForPaidTargets(_)
            | StackEffect::CopyForOtherOpponents
            | StackEffect::RetargetAnyOthers
            | StackEffect::RetargetByGreatestReveal { .. }
            | StackEffect::ExileRemembered { .. }
            | StackEffect::PutRemembered { .. } => Foreseen::Skipped,
        }
    }
}

impl Bring {
    /// Which kind of instruction this is ([`Effect::foresee`]).
    pub(super) const fn foresee(&self) -> Foreseen {
        match self {
            // They ask nothing, unless what enters does.
            Bring::SizedTokensArriving(..)
            | Bring::ExileUntilLeaves { .. }
            | Bring::ExileNoting(_)
            | Bring::ReturnNoted(_)
            | Bring::ReturnCountedByType { .. }
            | Bring::ReturnCountedByFilter { .. }
            | Bring::TokenWithStats { .. }
            | Bring::CopiesBlocking(..)
            | Bring::PutBlocking { .. } => Foreseen::CarriedOut,
            // A player chooses, or it reads a hidden card.
            Bring::SearchZonesOrOutside { .. }
            | Bring::WishOrExile { .. }
            | Bring::WishTwoDifferentOpponentChooses
            | Bring::SearchOutsideSplit { .. }
            | Bring::ExileUntilCastOne { .. }
            | Bring::ExileUntilToHand { .. }
            | Bring::PlayFromOutsideThisTurn
            | Bring::CastAnyNumberFromOutsideFree { .. }
            | Bring::ExchangeHandAndLibrary(_)
            | Bring::SizedTokensOfChosen(_)
            | Bring::TokenWithSizeArriving { .. }
            | Bring::OpenAttractions { .. }
            | Bring::IntoCommandZone(_) => Foreseen::Skipped,
        }
    }
}

impl KeepEffect {
    /// Which kind of instruction this is ([`Effect::foresee`]). What the last
    /// destroys depends on what the players choose to keep.
    pub(super) const fn foresee(&self) -> Foreseen {
        match self {
            KeepEffect::ByPower { .. }
            | KeepEffect::UpTo { .. }
            | KeepEffect::Exactly { .. }
            | KeepEffect::ByType { .. }
            | KeepEffect::DestroyRestByType { .. } => Foreseen::Skipped,
        }
    }
}

impl ManaGain {
    /// Which kind of instruction this is ([`Effect::foresee`]). It only adds mana.
    pub(super) const fn foresee(&self) -> Foreseen {
        match self {
            ManaGain::Choice { .. }
            | ManaGain::OfKind { .. }
            | ManaGain::Product { .. }
            | ManaGain::InAnyCombination { .. }
            | ManaGain::InAnyCombinationOf(_)
            | ManaGain::KeptInColors(_)
            | ManaGain::RestrictedCombination { .. }
            | ManaGain::KeptRestrictedCombination { .. }
            | ManaGain::OfOneColor { .. }
            | ManaGain::TwoColors(_)
            | ManaGain::Kept { .. }
            | ManaGain::KeptRestricted { .. } => Foreseen::CarriedOut,
        }
    }
}
