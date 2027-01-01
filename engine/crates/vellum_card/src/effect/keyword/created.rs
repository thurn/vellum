//! The predefined tokens that keyword actions create.

use super::{CombatEffect, DesignationEffect, FaceDownEffect, KeywordEffect, NextSpellEffect};
use crate::definition::CardDef;
use crate::effect::{Amount, Effect, Players};

impl KeywordEffect {
    /// The predefined token it creates, which its card lists among what it creates
    /// ([`CardDef::creates`]).
    pub const fn token(&self) -> Option<&'static CardDef> {
        match *self {
            KeywordEffect::Incubate { token, .. }
            | KeywordEffect::Investigate { token, .. }
            | KeywordEffect::InvestigateTimes { token, .. }
            | KeywordEffect::CreateAttached { token, .. }
            | KeywordEffect::Recruit { token, .. }
            | KeywordEffect::Fabricate { token, .. }
            | KeywordEffect::Endure { token, .. }
            | KeywordEffect::FightPairedTokens { token, .. }
            | KeywordEffect::Mobilize { token, .. } => Some(token),
            KeywordEffect::EmpowerJace(_) => Some(&super::JACE_TOKEN),
            KeywordEffect::Bolster { .. }
            | KeywordEffect::Blight { .. }
            | KeywordEffect::ShuffleIntoTop { .. }
            | KeywordEffect::BuryThoseRestOnTop { .. }
            | KeywordEffect::PairedWith(_)
            | KeywordEffect::RememberSacrificedOnSpell
            | KeywordEffect::NoteNumberOnSpell(_)
            | KeywordEffect::ChooseSector
            | KeywordEffect::MillUntil { .. }
            | KeywordEffect::RememberPlayer { .. }
            | KeywordEffect::Connive { .. }
            | KeywordEffect::Learn(_)
            | KeywordEffect::Clash { .. }
            | KeywordEffect::DoublingFlips { .. }
            | KeywordEffect::Exploit
            | KeywordEffect::Populate { .. }
            | KeywordEffect::PopulateArriving { .. }
            | KeywordEffect::Echo
            | KeywordEffect::CumulativeUpkeepAction(_)
            | KeywordEffect::Recover
            | KeywordEffect::Pair { .. }
            | KeywordEffect::Champion { .. }
            | KeywordEffect::IgnoreThis
            | KeywordEffect::MayPayToEnd(_)
            | KeywordEffect::Convert(_)
            | KeywordEffect::PhaseIn(_)
            | KeywordEffect::PhaseOutUntilVisitRoll { .. }
            | KeywordEffect::PhaseSwap { .. }
            | KeywordEffect::CombatOnly(_)
            | KeywordEffect::RollPlanarDie
            | KeywordEffect::ReturnConverted(_)
            | KeywordEffect::RepeatDamageWatch(_, _)
            | KeywordEffect::DelayForCountersPut(_)
            | KeywordEffect::LookAgainForLife { .. }
            | KeywordEffect::Harness
            | KeywordEffect::NoteManaSpent
            | KeywordEffect::NoteManaAmountSpent
            | KeywordEffect::CopyEachAndOfferCast(_)
            | KeywordEffect::ReflectPrevented
            | KeywordEffect::Cipher
            | KeywordEffect::ExileAndGrantCombatCast { .. }
            | KeywordEffect::Paradigm
            | KeywordEffect::Myriad
            | KeywordEffect::AuraSwap
            | KeywordEffect::Haunt
            | KeywordEffect::GainSuspend(_)
            | KeywordEffect::GainInExile(_)
            | KeywordEffect::GrantSpellAbility(_)
            | KeywordEffect::LinkExiled { .. }
            | KeywordEffect::DigBothAndFight { .. }
            | KeywordEffect::CantBeCountered(_)
            | KeywordEffect::MoveAllCounters { .. }
            | KeywordEffect::MoveAllCountersOfKind { .. }
            | KeywordEffect::MoveCounters { .. }
            | KeywordEffect::CopyKeywordCounters { .. }
            | KeywordEffect::Players(_)
            | KeywordEffect::MayPlaneswalk(_)
            | KeywordEffect::ChaosEnsues
            | KeywordEffect::NextResolveToHand { .. }
            | KeywordEffect::ExileOnResolve(_)
            | KeywordEffect::DestroyThenDamageByPower { .. }
            | KeywordEffect::ExtraTurn(_)
            | KeywordEffect::Ante(_)
            | KeywordEffect::NextTime(_)
            | KeywordEffect::Behold { .. }
            | KeywordEffect::WishUnrevealed { .. }
            | KeywordEffect::PutFromOutsideUnrevealed { .. }
            | KeywordEffect::ChooseRandomNumber { .. }
            | KeywordEffect::ExcessToController { .. }
            | KeywordEffect::ModifyAtRandom(_)
            | KeywordEffect::ChangeLoyalty(_)
            | KeywordEffect::CollectEvidenceX(_)
            | KeywordEffect::DiscardSharingNames { .. }
            | KeywordEffect::ManaOfMilledSymbols(_)
            | KeywordEffect::RemoveAllBut { .. }
            | KeywordEffect::ExileAndCollectEvidence { .. } => None,
            KeywordEffect::FaceDown(effect) => effect.token(),
            KeywordEffect::Combat(effect) => effect.token(),
            KeywordEffect::NextSpell(effect) => effect.token(),
            KeywordEffect::Designation(effect) => effect.token(),
        }
    }
}

impl Effect {
    /// The predefined token kinds this instruction creates, with their recipients and counts.
    pub fn created_token_kinds(&self) -> impl Iterator<Item = (Players, &'static CardDef, Amount)> {
        let (player, kinds) = if let Effect::CreateTokensTogether(player, kinds) = *self {
            (player, kinds)
        } else {
            (Players::You, &[][..])
        };
        let (each_player, each, amount) = if let Effect::CreateTokensOfEach {
            player,
            tokens,
            count,
        } = *self
        {
            (player, tokens, count)
        } else {
            (Players::You, &[][..], Amount::Fixed(0))
        };
        self.created_tokens()
            .into_iter()
            .chain(
                kinds
                    .iter()
                    .map(move |&(token, count)| (player, token, Amount::Fixed(count))),
            )
            .chain(each.iter().map(move |&token| (each_player, token, amount)))
    }

    /// The count and recipient for the named predefined token.
    pub fn creates_named_token(&self, name: &str) -> Option<(Players, Amount)> {
        self.created_token_kinds()
            .find_map(|(player, token, count)| (token.name == name).then_some((player, count)))
    }

    /// Who creates which token and how many, when the instruction creates tokens of one
    /// definition: "create a Clue token" and "investigate" alike.
    pub const fn created_tokens(&self) -> Option<(Players, &'static CardDef, Amount)> {
        if let Effect::CreateTokens {
            player,
            token,
            count,
            ..
        } = *self
        {
            Some((player, token, count))
        } else if let Effect::CreateTokensBlocking(made) = *self {
            Some((made.player, made.token, made.count))
        } else if let Effect::CreateTokensAttachedToPlayer {
            controller,
            token,
            amount,
            ..
        } = *self
        {
            Some((controller, token, amount))
        } else if let Effect::Keyword(&KeywordEffect::Investigate {
            player,
            count,
            token,
        }) = *self
        {
            Some((player, token, Amount::Fixed(count)))
        } else if let Effect::Keyword(&KeywordEffect::InvestigateTimes {
            player,
            times,
            token,
        }) = *self
        {
            Some((player, token, *times))
        } else {
            None
        }
    }
}

impl FaceDownEffect {
    /// The predefined token it creates ([`KeywordEffect::token`]).
    pub(super) const fn token(&self) -> Option<&'static CardDef> {
        match self {
            FaceDownEffect::ExileFaceDown(_)
            | FaceDownEffect::ExileFaceDownLinked(_)
            | FaceDownEffect::ExileFaceDownSeenBy { .. }
            | FaceDownEffect::ExileFaceDownLinkedSeenBy { .. }
            | FaceDownEffect::CloakShuffled(_)
            | FaceDownEffect::CloakShuffledTapped(_)
            | FaceDownEffect::ManifestShuffled(_)
            | FaceDownEffect::ReturnFaceDown(_)
            | FaceDownEffect::ReturnFaceDownUnder(..)
            | FaceDownEffect::ReturnFaceDownTappedAs(..)
            | FaceDownEffect::PutFaceDownWithNotedName { .. }
            | FaceDownEffect::ReturnFaceDownLand { .. }
            | FaceDownEffect::TurnFaceDownAs(..)
            | FaceDownEffect::MayCastCopyWithNotedName => None,
        }
    }
}

impl CombatEffect {
    /// The predefined token it creates ([`KeywordEffect::token`]).
    pub(super) const fn token(&self) -> Option<&'static CardDef> {
        match self {
            CombatEffect::EndCombatPhase
            | CombatEffect::PhasesAfterFirst(_)
            | CombatEffect::ReselectAttackTarget { .. }
            | CombatEffect::ReselectAttackedPlayer(_)
            | CombatEffect::MoveAttackers { .. }
            | CombatEffect::AttackAfterControl { .. }
            | CombatEffect::RemoveFromCombat(_)
            | CombatEffect::RemoveFromCombatUnblocking(_)
            | CombatEffect::SwapWhatTheyBlock(_)
            | CombatEffect::MoveBlocker { .. }
            | CombatEffect::MayMoveBlocker { .. }
            | CombatEffect::BecomeAttacking { .. }
            | CombatEffect::ExchangeBlockers(_) => None,
        }
    }
}

impl NextSpellEffect {
    /// The predefined token it creates ([`KeywordEffect::token`]).
    pub(super) const fn token(&self) -> Option<&'static CardDef> {
        match self {
            NextSpellEffect::NextSpellCantBeCountered(_)
            | NextSpellEffect::NextSpellHas(..)
            | NextSpellEffect::NextSpellCostsLess(..)
            | NextSpellEffect::NextSpellReduction(_)
            | NextSpellEffect::NextSpellLifeCost
            | NextSpellEffect::NextSpellCascade(_)
            | NextSpellEffect::NextCascadeFor(_)
            | NextSpellEffect::NextSpellFree(..)
            | NextSpellEffect::NextSpellHasStorm(..)
            | NextSpellEffect::NextSpellMayFlash(_) => None,
        }
    }
}

impl DesignationEffect {
    /// The predefined token it creates ([`KeywordEffect::token`]).
    pub(super) const fn token(&self) -> Option<&'static CardDef> {
        match self {
            DesignationEffect::BecomeRenowned(_)
            | DesignationEffect::Suspect(_)
            | DesignationEffect::Detain(_)
            | DesignationEffect::Unsuspect(_)
            | DesignationEffect::Ungoad(_)
            | DesignationEffect::GoadNamedHere
            | DesignationEffect::BecomeSaddled(_) => None,
        }
    }
}
