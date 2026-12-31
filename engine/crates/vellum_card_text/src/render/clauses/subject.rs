//! Which player carries out an instruction, so clauses with one subject can be joined.

use crate::effect::{Effect, Players};
use vellum_card::{KeepEffect, ManaGain};

/// The player an instruction is about, when it is one a player carries out.
#[allow(clippy::too_many_lines, reason = "each effect is listed")]
pub(in crate::render) fn subject_of(effect: &Effect) -> Option<Players> {
    match *effect {
        Effect::Keyword(keyword) => keyword.subject(),
        Effect::Sequence(effects) => effects.first().and_then(subject_of),
        Effect::DiscardCards(cards) => crate::render::Ctx::whole_hands(cards),
        Effect::May { effect, .. }
        | Effect::Unless { effect, .. }
        | Effect::UnlessAny { effect, .. } => subject_of(effect),
        Effect::If { then, .. } => subject_of(then),
        // "Each player loses half their life, then discards two cards": one subject, whether the
        // instruction names the players itself or is done for each of them.
        Effect::ForEachPlayer {
            players, effect, ..
        } if subject_of(effect) == Some(Players::ThatPlayer) => Some(players),
        Effect::Repeat { body, .. } => subject_of(body),
        Effect::SearchZones { searcher, .. } => Some(searcher),
        Effect::RollDie(crate::Roll { player, .. })
        | Effect::Modify {
            modifications: &[crate::Modification::ControlBy(player)],
            ..
        } => Some(*player),
        Effect::Keep(
            KeepEffect::UpTo {
                player: players, ..
            }
            | KeepEffect::ByPower { players, .. }
            | KeepEffect::Exactly { players, .. }
            | KeepEffect::ByType { players, .. }
            | KeepEffect::DestroyRestByType { players, .. },
        ) => Some(players),
        Effect::Choose { player, .. }
        | Effect::ChooseCards { player, .. }
        | Effect::SacrificeChosen { player, .. }
        | Effect::ChooseValue { player, .. }
        | Effect::LookAt { player, .. }
        | Effect::PutBack { player, .. }
        | Effect::PutAnyOnBottom { player }
        | Effect::ExchangeZones(vellum_card::ExchangeZones { player, .. })
        | Effect::Shuffle { player }
        | Effect::ChangeSpeed { player, .. }
        | Effect::ShuffleInto { player, .. }
        | Effect::ShuffleTogether {
            players: player, ..
        }
        | Effect::Dig { player, .. }
        | Effect::ExileUntil { player, .. }
        | Effect::RevealUntil { player, .. }
        | Effect::RevealUntilCounted { player, .. }
        | Effect::Fateseal { player, .. }
        | Effect::Search { player, .. }
        | Effect::Draw { player, .. }
        | Effect::Discard { player, .. }
        | Effect::DiscardUpTo { player, .. }
        | Effect::DrawUpTo { player, .. }
        | Effect::DiscardAtRandom { player, .. }
        | Effect::DiscardAnyNumberAtRandom { player }
        | Effect::Mill { player, .. }
        | Effect::Scry { player, .. }
        | Effect::Surveil { player, .. }
        | Effect::Discover { player, .. }
        | Effect::GainLife { player, .. }
        | Effect::LoseLife { player, .. }
        | Effect::CreateTokens { player, .. }
        | Effect::CreateTokensTogether(player, _)
        | Effect::CreateTokensOfEach { player, .. }
        | Effect::CreateCopies { player, .. }
        | Effect::CreateSizedTokens(&crate::SizedTokens { player, .. })
        | Effect::CreateTokensWithCounters(&crate::CounteredTokens { player, .. })
        | Effect::CreateTokensBlocking(crate::BlockingTokens { player, .. })
        | Effect::CreateTokensAttachedToPlayer {
            controller: player, ..
        }
        | Effect::Mana(
            ManaGain::Choice { player, .. }
            | ManaGain::OfKind { player, .. }
            | ManaGain::Kept { player, .. }
            | ManaGain::KeptRestricted { player, .. }
            | ManaGain::InAnyCombination { player, .. }
            | ManaGain::RestrictedCombination { player, .. }
            | ManaGain::KeptRestrictedCombination { player, .. }
            | ManaGain::InAnyCombinationOf(crate::ManaInColorsOf { player, .. })
            | ManaGain::KeptInColors(crate::KeptManaInColors { player, .. })
            | ManaGain::OfOneColor { player, .. }
            | ManaGain::TwoColors(&crate::TwoColorMana { player, .. })
            | ManaGain::Product { player, .. },
        )
        | Effect::PermitCast { player, .. }
        | Effect::PermitCastFreeFor { player, .. }
        | Effect::MayCast { player, .. }
        | Effect::MayCastUpTo { player, .. }
        | Effect::UntapUpTo { player, .. }
        | Effect::AddPlayerCounters { player, .. }
        | Effect::RemoveAllCountersFrom(crate::Recipients::Players(player))
        | Effect::MayPayAnyLife { player }
        | Effect::MayPayUpTo { player, .. }
        | Effect::MayPayAnyTimes { player, .. }
        | Effect::MayPayBoundedX { player, .. }
        | Effect::MayPayAnyCounters { player, .. }
        | Effect::MayPay { player, .. }
        | Effect::GetEmblem { player, .. }
        | Effect::Amass { player, .. }
        | Effect::ManifestDread(player)
        | Effect::Manifest(crate::Manifest { player, .. })
        | Effect::FlipCoin(player)
        | Effect::WinGame(player)
        | Effect::TakeDesignation { player, .. }
        | Effect::VentureIntoUndercity { player }
        | Effect::Venture { player }
        | Effect::RingTempts(player)
        | Effect::LoseGame(player)
        | Effect::ExtraTurn(player, _) => Some(player),
        Effect::ForLinkedPlayer(inner) | Effect::OwnersPut(inner) => subject_of(inner),
        Effect::MarkAbilityUsed
        | Effect::LinkPlayer(_)
        | Effect::LinkChosen
        | Effect::NoteLifeLost
        | Effect::Proliferate
        | Effect::ItBecomes(_)
        | Effect::Subgame
        | Effect::DrawGame
        | Effect::CumulativeUpkeep
        | Effect::LoseLifeUnlessEach { .. }
        | Effect::EachMayPay { .. }
        | Effect::OnStack(_)
        | Effect::EndTurn
        | Effect::AdditionalStep(_)
        | Effect::AdditionalStepPhases(..)
        | Effect::AdditionalPhases { .. }
        | Effect::PhasesAfterSecondMain(_)
        | Effect::RestartGame { .. }
        | Effect::FirstWilling(..)
        | Effect::FirstToPay { .. } => None,
        Effect::ForEachPlayer { .. }
        | Effect::ForEachObject { .. }
        | Effect::ForEachTarget { .. }
        | Effect::ForEachColor(_)
        | Effect::WithSavedCount(..)
        | Effect::Choice(_)
        | Effect::OneOf(_)
        | Effect::ChooseAtRandom(_)
        | Effect::ChooseRandomUpTo { .. }
        | Effect::ChooseFor(_)
        | Effect::Counter(_)
        | Effect::CopySpell { .. }
        | Effect::CounterInto { .. }
        | Effect::Destroy { .. }
        | Effect::Regenerate(_)
        | Effect::RegenerateThen { .. }
        | Effect::RemoveAllDamage(_)
        | Effect::Tap(_)
        | Effect::Untap(_)
        | Effect::SwapTapped(_)
        | Effect::SkipNextUntap(_)
        | Effect::Unattach(_)
        | Effect::ReattachAura { .. }
        | Effect::ReattachEachToChosenOpponent(_)
        | Effect::AttachToPlayer { .. }
        | Effect::ExiledInstead { .. }
        | Effect::PhaseOut(_)
        | Effect::PhaseOutUntilThisLeaves { .. }
        | Effect::Goad(_)
        | Effect::SetPrepared { .. }
        | Effect::Exile(_)
        | Effect::Airbend(_)
        | Effect::ExileUntilThisLeaves(_)
        | Effect::ExileLinked(_)
        | Effect::Sacrifice(_)
        | Effect::ReturnToHand(_)
        | Effect::PutIntoGraveyard(_)
        | Effect::ReturnToBattlefield(_)
        | Effect::PutOntoBattlefield(_)
        | Effect::PutOntoAttached { .. }
        | Effect::PutOntoAttachedToPlayer { .. }
        | Effect::ReturnTransformed { .. }
        | Effect::ReturnTransformedAttached(_)
        | Effect::ReturnFlipped(_)
        | Effect::ReturnWithLandsTapped(_)
        | Effect::Transform(_)
        | Effect::Meld(_)
        | Effect::MeldAttacking(_)
        | Effect::Flip(_)
        | Effect::BecomeBlocked(_)
        | Effect::TurnFaceUp(_)
        | Effect::TurnFaceDown(_)
        | Effect::Doors { .. }
        | Effect::Reveal(_)
        | Effect::PutIntoLibrary { .. }
        | Effect::Explore(_)
        | Effect::Mutate(_)
        | Effect::DealDamage { .. }
        | Effect::DealDamageToEach { .. }
        | Effect::DealDamageExcess { .. }
        | Effect::DealDamageUnpreventable { .. }
        | Effect::DealDamageUnstoppable { .. }
        | Effect::PreventDamage { .. }
        | Effect::AddCounters { .. }
        | Effect::AddCounterOfChoice { .. }
        | Effect::AddRandomMissingCounter { .. }
        | Effect::DistributeCounters { .. }
        | Effect::DistributeCountersBy { .. }
        | Effect::Earthbend { .. }
        | Effect::Assimilate(_)
        | Effect::RemoveCounters { .. }
        | Effect::RemovePlayerCounters { .. }
        | Effect::RemoveAllCounters(_)
        | Effect::RemoveAllCountersFrom(_)
        | Effect::DoubleCounters { .. }
        | Effect::DoublePlayerCounters { .. }
        | Effect::MoveCounter { .. }
        | Effect::MoveOneOfEachMissingCounter { .. }
        | Effect::MoveSomeCounters { .. }
        | Effect::PutCountersOf { .. }
        | Effect::AddCountersToBoth { .. }
        | Effect::AddCounterKinds { .. }
        | Effect::PutOneOfEachTriggeredCounterKind(_)
        | Effect::PutTriggeredCounters(_)
        | Effect::AddCountersUpTo { .. }
        | Effect::EntersWithAdditional { .. }
        | Effect::Monstrosity(_)
        | Effect::Adapt(_)
        | Effect::Modify { .. }
        | Effect::ModifyByChoice(_)
        | Effect::ChangeText { .. }
        | Effect::NoteLifeTotal(_)
        | Effect::ExchangeLife { .. }
        | Effect::ExchangeLifeAndPower { .. }
        | Effect::ExchangeLifeAndToughness { .. }
        | Effect::ExchangeLifeBetween(_)
        | Effect::SetLife { .. }
        | Effect::ExchangeControl(..)
        | Effect::SacrificeAndReturn { .. }
        | Effect::ExchangeRulesText(..)
        | Effect::DealDamageSplit { .. }
        | Effect::DamageTargetAndCreatures { .. }
        | Effect::DealDamageToPlayerOrPlaneswalker { .. }
        | Effect::DealDamageFromExcess { .. }
        | Effect::DealDamageFrom { .. }
        | Effect::Fight(..)
        | Effect::MutualDamage { .. }
        | Effect::DealDamageToThemselves(_)
        | Effect::DealDamageByEach { .. }
        | Effect::BecomeCopy { .. }
        | Effect::Attach { .. }
        | Effect::EquipPlaneswalker(_)
        | Effect::ChangeRule { .. }
        | Effect::ReplaceDamage { .. }
        | Effect::ReplaceUntil { .. }
        | Effect::ReplaceNextDraw { .. }
        | Effect::ChangeMana { .. }
        | Effect::GainGraveyardCast { .. }
        | Effect::GrantCardAbility(_)
        | Effect::ControlPlayer(..)
        | Effect::ControlPlayerBy { .. }
        | Effect::Wish { .. }
        | Effect::Bring(_)
        | Effect::Delay { .. }
        | Effect::GrantTrigger { .. }
        | Effect::Reflexive { .. }
        | Effect::Throw(_)
        | Effect::GainLinkedLife
        | Effect::RollAgain
        | Effect::ReverseTurnOrder => Some(Players::You),
    }
}
