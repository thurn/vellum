//! Which memos the layers read, so that writing one makes their results stale.
//! Implements: none. Classifies the entries of the memo store.

use super::{Memo, ObjectMarks};
use crate::layout::Layout;

impl<L: Layout> Memo<L> {
    /// Whether the layers read it: a static ability may apply only while a cost was paid,
    /// as one with impending does
    /// (see [CR 702.176a](https://yawgatog.com/resources/magic-rules/#R702176a)), while a
    /// creature is paired or is a Ring-bearer, or while it is renowned or saddled, or may give the
    /// keywords of the cards its spell delved.
    #[inline]
    pub(super) fn layer_input(self) -> bool {
        match self {
            Memo::Paid(_)
            | Memo::Cast(_)
            | Memo::ClassLevel(_)
            | Memo::Solved
            | Memo::Monstrous
            | Memo::AttackedBattle
            | Memo::DealtCombatDamage
            | Memo::Attacks(..)
            | Memo::PairedWith(_)
            | Memo::PairedUnder(_)
            | Memo::ChosenAsEntered(_)
            | Memo::StoredDie(..)
            | Memo::DelvedKeywords(_)
            | Memo::DelvedHexproof(_)
            | Memo::CreatedBy(_)
            | Memo::RingBearer(_)
            | Memo::EncodedOn(_)
            | Memo::ExiledCombatCast(_) => true,
            Memo::Marks(marks) => marks.intersects(ObjectMarks::LAYER_INPUTS),
            Memo::X(_)
            | Memo::ExiledWith(_)
            | Memo::LastChosenBy(_)
            | Memo::LastExiled(_)
            | Memo::ExiledFor(_)
            | Memo::Haunts(_)
            | Memo::ExiledUntil(_)
            | Memo::Chosen(_)
            | Memo::ShelvedUnder(_)
            | Memo::SecretChoice { .. }
            | Memo::SecretOpponent { .. }
            | Memo::FaceUnderCopy(_)
            | Memo::NotedLife(_)
            | Memo::NotedCardName(_)
            | Memo::EntryLifePaid(_)
            | Memo::NotedType(_)
            | Memo::NotedMana(_)
            | Memo::NotedManaOf(..)
            | Memo::NotedCounters(..)
            | Memo::LinkedPlayer(_)
            | Memo::Really(_)
            | Memo::PutOntoBattlefieldWith(_)
            | Memo::AssimilatedWith(_)
            | Memo::CounterPutBy(_)
            | Memo::PhasedOutUnder(_)
            | Memo::PhasedOutUntil(_)
            | Memo::PhasedOutUntilRoll(..)
            | Memo::PhasedOutWith(_)
            | Memo::PhasesInTapped
            | Memo::PartOf(_)
            | Memo::ExileViewers(_)
            | Memo::FaceDownUnder(_)
            | Memo::LeftPileOf(_)
            | Memo::ExiledFaceDownWith(_)
            | Memo::Morphed
            | Memo::TurnsUpWhenUsed
            | Memo::CombatBand(_)
            | Memo::LeftRight(_)
            | Memo::Prepared(_)
            | Memo::CastFromGraveyard(_)
            | Memo::ControlledBy(_)
            | Memo::OwesSacrifice(..)
            | Memo::PutOntoBattlefieldBy(_)
            | Memo::Convoked(_)
            | Memo::WasAttachedTo(_)
            | Memo::CrewedBy(_)
            | Memo::CrewedByKinds(_)
            | Memo::SacrificedWith(_)
            | Memo::BuriedWith(_)
            | Memo::Mounted(_)
            | Memo::Crewed(_)
            | Memo::TappedToPayFor(_)
            | Memo::DamagedBy(_)
            | Memo::DiedDamagedBy(_)
            | Memo::DamagedThisGameBy(_)
            | Memo::SoleTarget(_)
            | Memo::ResolvingTarget(_)
            | Memo::EmblemOf(_)
            | Memo::ReturnSource(_)
            | Memo::ExileOfferedBy(_)
            | Memo::ExilesAsResolves(_)
            | Memo::ConvokerLeft(_)
            | Memo::WasBlocking(_)
            | Memo::BlockedEarlierBy(_)
            | Memo::InBlockThisTurnWith(_)
            | Memo::WasBlockedBy(_)
            | Memo::Modes(_)
            | Memo::ColorsSpent(_)
            | Memo::ManaSpent(_)
            | Memo::ColorSpent(_, _)
            | Memo::ManaSpentFrom(_, _)
            | Memo::NumberForSpell(_)
            | Memo::ConvokedBy(_)
            | Memo::EmergeToughness(_)
            | Memo::LastDrawn
            | Memo::Drawn
            | Memo::CostAttackedPlayer(_)
            | Memo::CostAttackedPlaneswalker(_)
            | Memo::DamageTaken(_)
            | Memo::Damaged
            | Memo::NoncombatDamaged
            | Memo::CombatDamagedCreature
            | Memo::DamagedAnotherCreature
            | Memo::Resolutions(..)
            | Memo::AbilityUsedThisTurn(_)
            | Memo::AbilityTriggered { .. }
            | Memo::Protector(_)
            | Memo::Manifested
            | Memo::CraftMaterial
            | Memo::ExiledByAbilityOf(_)
            | Memo::ExiledBeforeShuffle(_)
            | Memo::TurnedFaceDown
            | Memo::CastFrom(_)
            | Memo::HadFlashback
            | Memo::EnteredFrom(_)
            | Memo::Spliced(_)
            | Memo::Kicked(_)
            | Memo::Devoured(_)
            | Memo::DevouredMatching(_)
            | Memo::Mutated(_)
            | Memo::GiftTo(_)
            | Memo::AbilityUsedOnce(_)
            | Memo::ModeChosen { .. }
            | Memo::ModeChosenThisTurn { .. }
            | Memo::ReducedWith(_)
            | Memo::Holds(_)
            | Memo::DiscardedOn { .. }
            | Memo::LorePutBy(_)
            | Memo::TargetedBy(_)
            | Memo::LoyaltyExtra(_)
            | Memo::AlsoExertedBy(_)
            | Memo::Doors(_)
            | Memo::TributePaid
            | Memo::CastRank(..)
            | Memo::CastOrdinal(..)
            | Memo::CastThisTurn(..)
            | Memo::PutIntoGraveyardThisCombat
            | Memo::BlockedThisTurn
            | Memo::CameUnderControlThisTurn
            | Memo::DeclaredThisCombat
            | Memo::PutIntoGraveyardThisTurn(_)
            | Memo::CombatDamaged(_)
            | Memo::DamagedPlayers(_)
            | Memo::AttackedOrBlockedSinceUpkeep(_)
            | Memo::InBlockSinceUpkeep(_)
            | Memo::Met(..)
            | Memo::EnteredSinceTurnOf(_)
            | Memo::FirstEntry(..)
            | Memo::FirstEntryLastTurn(..)
            | Memo::HeldAsCast(_)
            | Memo::AmountAsCast(..)
            | Memo::SpellTakenFrom(_)
            | Memo::ExileOfferedTo(_)
            | Memo::ExiledBy(_)
            | Memo::MadeExiledBy(_)
            | Memo::ExilesInsteadFor(_)
            | Memo::AssistUndone(_)
            | Memo::AssistedBy(..)
            | Memo::ExiledThisTurnBy(_)
            | Memo::SurveilledBy(_)
            | Memo::MilledThisTurn
            | Memo::PhyrexianLife(_)
            | Memo::PaidCounters(..)
            | Memo::CountersLeaving(..)
            | Memo::TimesPaid(..)
            | Memo::GrantedReplicate(..)
            | Memo::GrantedReplicateCost(..)
            | Memo::GrantedReplicateLife(_)
            | Memo::AddedParts(_)
            | Memo::Sector(_)
            | Memo::Attraction(_)
            | Memo::RecentAttacks(..)
            | Memo::TurnsAttacked(..)
            | Memo::WorldRank(_) => false,
        }
    }
}
