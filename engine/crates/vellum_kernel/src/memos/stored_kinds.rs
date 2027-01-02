//! Which kinds of a store's [`Kinds`] each memo is kept under.
//!
//! Implements: none. Files each memo so that a reader can skip a store that has none of its kind.

use super::{Kinds, Layout, Memo};

impl<L: Layout> Memo<L> {
    /// The bits of its kinds in a store's [`Kinds`].
    #[inline]
    pub(super) fn kinds(self) -> u32 {
        match self {
            Memo::Paid(paid) => Kinds::paid(paid),
            Memo::X(_)
            | Memo::TimesPaid(..)
            | Memo::Kicked(_)
            | Memo::Devoured(_)
            | Memo::DevouredMatching(_)
            | Memo::Mutated(_) => Kinds::X,
            Memo::ExiledWith(_)
            | Memo::LastChosenBy(_)
            | Memo::ExiledFor(_)
            | Memo::EncodedOn(_)
            | Memo::ExiledCombatCast(_)
            | Memo::Haunts(_)
            | Memo::CraftMaterial
            | Memo::ExiledByAbilityOf(_)
            | Memo::ExiledBeforeShuffle(_) => Kinds::EXILED_WITH,
            Memo::ExiledUntil(_)
            | Memo::PhasedOutUntil(_)
            | Memo::PhasedOutUntilRoll(..)
            | Memo::PhasesInTapped => Kinds::EXILED_UNTIL,
            Memo::Chosen(_)
            | Memo::ShelvedUnder(_)
            | Memo::ModeChosen { .. }
            | Memo::SecretChoice { .. }
            | Memo::SecretOpponent { .. }
            | Memo::NotedLife(_)
            | Memo::NotedCardName(_)
            | Memo::EntryLifePaid(_)
            | Memo::NotedType(_)
            | Memo::StoredDie(..)
            | Memo::NotedMana(_)
            | Memo::NotedManaOf(..)
            | Memo::NotedCounters(..)
            | Memo::LinkedPlayer(_) => Kinds::CHOSEN,
            Memo::Really(_) | Memo::Doors(_) | Memo::FaceUnderCopy(_) => Kinds::REALLY,
            Memo::PutOntoBattlefieldWith(_)
            | Memo::AssimilatedWith(_)
            | Memo::CounterPutBy(_)
            | Memo::PairedWith(_)
            | Memo::LastExiled(_)
            | Memo::PairedUnder(_)
            | Memo::CreatedBy(_) => Kinds::PUT_WITH,
            Memo::PhasedOutUnder(_) => Kinds::PHASED_OUT_UNDER,
            Memo::PartOf(_) => Kinds::PART_OF,
            Memo::LeftPileOf(_) => Kinds::LEFT_PILE,
            Memo::FaceDownUnder(_) | Memo::ExileViewers(_) => Kinds::FACE_DOWN_UNDER,
            Memo::Morphed | Memo::Manifested | Memo::TurnedFaceDown | Memo::Attraction(_) => {
                Kinds::MORPHED
            }
            Memo::TurnsUpWhenUsed | Memo::Holds(_) => Kinds::TURNS_UP,
            Memo::Cast(_)
            | Memo::CastFrom(_)
            | Memo::HadFlashback
            | Memo::EnteredFrom(_)
            | Memo::TributePaid
            | Memo::AmountAsCast(..)
            | Memo::HeldAsCast(_) => Kinds::CAST,
            Memo::ClassLevel(_) => Kinds::CLASS_LEVEL,
            Memo::Solved
            | Memo::Monstrous
            | Memo::AttackedBattle
            | Memo::DealtCombatDamage
            | Memo::Marks(_)
            | Memo::Sector(_)
            | Memo::WorldRank(_)
            | Memo::RingBearer(_)
            | Memo::OwesSacrifice(..) => Kinds::SOLVED,
            Memo::CombatBand(_)
            | Memo::LeftRight(_)
            | Memo::RecentAttacks(..)
            | Memo::TurnsAttacked(..) => Kinds::COMBAT_BAND,
            Memo::Prepared(_) => Kinds::PREPARED,
            Memo::CastFromGraveyard(_)
            | Memo::DamageTaken(_)
            | Memo::Damaged
            | Memo::NoncombatDamaged
            | Memo::CombatDamagedCreature
            | Memo::DamagedAnotherCreature
            | Memo::Resolutions(..)
            | Memo::AbilityUsedThisTurn(_)
            | Memo::AbilityTriggered { .. }
            | Memo::AbilityUsedOnce(_)
            | Memo::LorePutBy(_)
            | Memo::TargetedBy(_)
            | Memo::LoyaltyExtra(_)
            | Memo::DiscardedOn { .. }
            | Memo::ModeChosenThisTurn { .. }
            | Memo::CastThisTurn(..)
            | Memo::PutIntoGraveyardThisCombat
            | Memo::BlockedThisTurn
            | Memo::CameUnderControlThisTurn
            | Memo::DeclaredThisCombat
            | Memo::PutIntoGraveyardThisTurn(_)
            | Memo::ExiledThisTurnBy(_)
            | Memo::SurveilledBy(_)
            | Memo::MilledThisTurn
            | Memo::CombatDamaged(_)
            | Memo::DamagedPlayers(_)
            | Memo::AttackedOrBlockedSinceUpkeep(_)
            | Memo::InBlockSinceUpkeep(_)
            | Memo::Attacks(..)
            | Memo::Met(..)
            | Memo::EnteredSinceTurnOf(_)
            | Memo::FirstEntry(..)
            | Memo::FirstEntryLastTurn(..) => Kinds::USED_THIS_TURN,
            Memo::ControlledBy(_)
            | Memo::PutOntoBattlefieldBy(_)
            | Memo::Protector(_)
            | Memo::GiftTo(_)
            | Memo::ExiledBy(_)
            | Memo::MadeExiledBy(_)
            | Memo::ExilesInsteadFor(_)
            | Memo::SpellTakenFrom(_)
            | Memo::AlsoExertedBy(_)
            | Memo::ExileOfferedTo(_) => Kinds::CONTROLLED_BY,
            Memo::Convoked(_)
            | Memo::CrewedBy(_)
            | Memo::CrewedByKinds(_)
            | Memo::Mounted(_)
            | Memo::Crewed(_)
            | Memo::TappedToPayFor(_)
            | Memo::DamagedBy(_)
            | Memo::DiedDamagedBy(_)
            | Memo::DamagedThisGameBy(_)
            | Memo::PhasedOutWith(_)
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
            | Memo::ChosenAsEntered(_)
            | Memo::WasAttachedTo(_)
            | Memo::SacrificedWith(_)
            | Memo::BuriedWith(_)
            | Memo::ExiledFaceDownWith(_)
            | Memo::ReducedWith(_)
            | Memo::GrantedReplicate(..) => Kinds::CONVOKED,
            Memo::Modes(_) | Memo::Spliced(_) | Memo::CastRank(..) | Memo::CastOrdinal(..) => {
                Kinds::MODES
            }
            Memo::ColorsSpent(_)
            | Memo::AssistedBy(..)
            | Memo::ManaSpent(_)
            | Memo::ColorSpent(_, _)
            | Memo::ManaSpentFrom(_, _)
            | Memo::NumberForSpell(_)
            | Memo::EmergeToughness(_)
            | Memo::ConvokedBy(_)
            | Memo::DelvedKeywords(_)
            | Memo::DelvedHexproof(_)
            | Memo::PhyrexianLife(_)
            | Memo::PaidCounters(..)
            | Memo::CountersLeaving(..)
            | Memo::GrantedReplicateCost(..)
            | Memo::AddedParts(_)
            | Memo::GrantedReplicateLife(_) => Kinds::MANA_SPENT,
            Memo::Drawn | Memo::LastDrawn | Memo::AssistUndone(_) => Kinds::DRAWN,
            Memo::CostAttackedPlayer(_) | Memo::CostAttackedPlaneswalker(_) => Kinds::COST_ATTACKED,
        }
    }
}
