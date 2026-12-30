//! The predefined tokens that keyword actions create.

use super::KeywordEffect;
use crate::definition::CardDef;
use crate::effect::{Amount, Effect, Players};

impl KeywordEffect {
    /// The predefined token it creates, which its card lists among what it creates
    /// ([`CardDef::creates`]).
    #[allow(clippy::too_many_lines)] // One arm per KeywordEffect variant.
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
            | KeywordEffect::ExileFaceDown(_)
            | KeywordEffect::ShuffleIntoTop { .. }
            | KeywordEffect::PairedWith(_)
            | KeywordEffect::RememberSacrificedOnSpell
            | KeywordEffect::NoteNumberOnSpell(_)
            | KeywordEffect::ChooseSector
            | KeywordEffect::ExileFaceDownLinked(_)
            | KeywordEffect::ExileFaceDownSeenBy { .. }
            | KeywordEffect::ExileFaceDownLinkedSeenBy { .. }
            | KeywordEffect::CloakShuffled(_)
            | KeywordEffect::CloakShuffledTapped(_)
            | KeywordEffect::ManifestShuffled(_)
            | KeywordEffect::ReturnFaceDown(_)
            | KeywordEffect::ReturnFaceDownUnder(..)
            | KeywordEffect::ReturnFaceDownTappedAs(..)
            | KeywordEffect::PutFaceDownWithNotedName { .. }
            | KeywordEffect::ReturnFaceDownLand { .. }
            | KeywordEffect::Connive { .. }
            | KeywordEffect::Learn(_)
            | KeywordEffect::Clash { .. }
            | KeywordEffect::Exploit
            | KeywordEffect::Populate { .. }
            | KeywordEffect::PopulateArriving { .. }
            | KeywordEffect::Echo
            | KeywordEffect::CumulativeUpkeepAction(_)
            | KeywordEffect::Recover
            | KeywordEffect::BecomeRenowned(_)
            | KeywordEffect::Pair { .. }
            | KeywordEffect::Champion { .. }
            | KeywordEffect::Suspect(_)
            | KeywordEffect::Detain(_)
            | KeywordEffect::TurnFaceDownAs(..)
            | KeywordEffect::IgnoreThis
            | KeywordEffect::MayPayToEnd(_)
            | KeywordEffect::Unsuspect(_)
            | KeywordEffect::Convert(_)
            | KeywordEffect::PhaseIn(_)
            | KeywordEffect::CombatOnly(_)
            | KeywordEffect::RollPlanarDie
            | KeywordEffect::ReturnConverted(_)
            | KeywordEffect::Ungoad(_)
            | KeywordEffect::GoadNamedHere
            | KeywordEffect::RepeatDamageWatch(_, _)
            | KeywordEffect::DelayForCountersPut(_)
            | KeywordEffect::EndCombatPhase
            | KeywordEffect::ReselectAttackTarget { .. }
            | KeywordEffect::ReselectAttackedPlayer(_)
            | KeywordEffect::MoveAttackers { .. }
            | KeywordEffect::AttackAfterControl { .. }
            | KeywordEffect::RemoveFromCombat(_)
            | KeywordEffect::RemoveFromCombatUnblocking(_)
            | KeywordEffect::SwapWhatTheyBlock(_)
            | KeywordEffect::MoveBlocker { .. }
            | KeywordEffect::MayMoveBlocker { .. }
            | KeywordEffect::BecomeAttacking { .. }
            | KeywordEffect::ExchangeBlockers(_)
            | KeywordEffect::LookAgainForLife { .. }
            | KeywordEffect::Harness
            | KeywordEffect::NoteManaSpent
            | KeywordEffect::NoteManaAmountSpent
            | KeywordEffect::CopyEachAndOfferCast(_)
            | KeywordEffect::ReflectPrevented
            | KeywordEffect::Cipher
            | KeywordEffect::MayCastCopyWithNotedName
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
            | KeywordEffect::NextSpellCantBeCountered(_)
            | KeywordEffect::CantBeCountered(_)
            | KeywordEffect::MoveAllCounters { .. }
            | KeywordEffect::MoveAllCountersOfKind { .. }
            | KeywordEffect::MoveCounters { .. }
            | KeywordEffect::CopyKeywordCounters { .. }
            | KeywordEffect::Players(_)
            | KeywordEffect::NextSpellHas(..)
            | KeywordEffect::NextSpellCostsLess(..)
            | KeywordEffect::NextSpellReduction(_)
            | KeywordEffect::NextSpellLifeCost
            | KeywordEffect::NextSpellCascade(_)
            | KeywordEffect::NextCascadeFor(_)
            | KeywordEffect::MayPlaneswalk(_)
            | KeywordEffect::ChaosEnsues
            | KeywordEffect::NextSpellFree(..)
            | KeywordEffect::NextSpellHasStorm(..)
            | KeywordEffect::NextSpellMayFlash(_)
            | KeywordEffect::NextResolveToHand { .. }
            | KeywordEffect::ExileOnResolve(_)
            | KeywordEffect::BecomeSaddled(_)
            | KeywordEffect::DestroyThenDamageByPower { .. }
            | KeywordEffect::ExtraTurn(_)
            | KeywordEffect::Ante(_)
            | KeywordEffect::NextTime(_)
            | KeywordEffect::Behold { .. }
            | KeywordEffect::WishUnrevealed { .. }
            | KeywordEffect::ChooseRandomNumber { .. }
            | KeywordEffect::ExcessToController { .. }
            | KeywordEffect::ModifyAtRandom(_)
            | KeywordEffect::ChangeLoyalty(_)
            | KeywordEffect::CollectEvidenceX(_)
            | KeywordEffect::DiscardSharingNames { .. }
            | KeywordEffect::ManaOfMilledSymbols(_)
            | KeywordEffect::RemoveAllBut { .. }
            | KeywordEffect::ExileAndCollectEvidence { .. } => None,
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
