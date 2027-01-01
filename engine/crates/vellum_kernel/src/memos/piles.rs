//! The cards of merged and melded permanents, and those exiled face down together, in the memo
//! store.
//! Implements: none. Finds the cards that went somewhere together.

use super::{Kinds, Layout, Memo, State, Zone};
use crate::bitboard::Bitboard;
use crate::fixed::Full;
use crate::layout::{Number as _, Queue as _};

impl<L: Layout> State<L> {
    /// Whether any permanent is made of several cards now, a merged or melded one with a
    /// card under it ([`Memo::PartOf`]): one AND.
    #[inline]
    pub fn has_piles(&self) -> bool {
        self.memos.kinds.0 & Kinds::PART_OF != 0
    }

    /// `objects` with the other cards of each merged or melded permanent among them: what an
    /// instruction that moves them finds once they have moved (see [CR 713.8c]): "If an effect
    /// can find the new object that a melded permanent becomes as it leaves the battlefield, it
    /// finds both cards." The same holds of a merged permanent (see [CR 731.3c]): "it finds all
    /// of those objects." Read before the move. One AND while no permanent is made of several
    /// cards.
    ///
    /// [CR 713.8c]: https://yawgatog.com/resources/magic-rules/#R7138c
    /// [CR 731.3c]: https://yawgatog.com/resources/magic-rules/#R7313c
    #[inline]
    pub fn with_piles(&self, objects: Bitboard<L::Slot>) -> Bitboard<L::Slot> {
        if self.has_piles() {
            self.with_piles_now(objects)
        } else {
            objects
        }
    }

    /// The rare path of [`State::with_piles`], out of line.
    #[cold]
    #[inline(never)]
    fn with_piles_now(&self, objects: Bitboard<L::Slot>) -> Bitboard<L::Slot> {
        objects.fold(objects, |found, slot| {
            if self.object(slot).on_battlefield() {
                self.pile(slot)
                    .fold(found, |found, card| found | Bitboard::single(card))
            } else {
                found
            }
        })
    }

    /// The cards in exile that went there together from one merged or melded permanent,
    /// with the card in `slot` among them ([`Memo::ExiledFromPileOf`]): `slot` alone for any
    /// other card. The permanent's own card is among them only while it is the object that
    /// went to exile ([`super::Link`]). One AND while no such card is in exile.
    #[inline]
    pub fn exiled_together(&self, slot: L::Slot) -> Bitboard<L::Slot> {
        if self.memos.kinds.0 & Kinds::EXILED_FROM_PILE == 0 {
            return Bitboard::single(slot);
        }
        self.exiled_together_now(slot)
    }

    /// `exiled`, cards in exile, with every card that went there together with one of them
    /// ([`State::exiled_together`]). One AND while no such card is in exile.
    #[inline]
    pub fn all_exiled_together(&self, exiled: Bitboard<L::Slot>) -> Bitboard<L::Slot> {
        if self.memos.kinds.0 & Kinds::EXILED_FROM_PILE == 0 {
            return exiled;
        }
        exiled.fold(Bitboard::EMPTY, |all, slot| {
            all | self.exiled_together_now(slot)
        })
    }

    /// The rare path of [`State::exiled_together`], out of line.
    #[cold]
    #[inline(never)]
    fn exiled_together_now(&self, slot: L::Slot) -> Bitboard<L::Slot> {
        let pile = self.memos.of(Kinds::EXILED_FROM_PILE);
        let leader = pile
            .iter()
            .find_map(|e| match e.memo {
                Memo::ExiledFromPileOf(leader) => (e.slot == slot).then_some(leader),
                Memo::Paid(_)
                | Memo::X(_)
                | Memo::ExiledWith(_)
                | Memo::LastChosenBy(_)
                | Memo::ExiledFor(_)
                | Memo::EncodedOn(_)
                | Memo::ExiledCombatCast(_)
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
                | Memo::StoredDie(..)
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
                | Memo::ControlledBy(_)
                | Memo::OwesSacrifice(..)
                | Memo::PutOntoBattlefieldBy(_)
                | Memo::PartOf(_)
                | Memo::ExileViewers(_)
                | Memo::FaceDownUnder(_)
                | Memo::Morphed
                | Memo::TurnsUpWhenUsed
                | Memo::Holds(_)
                | Memo::TributePaid
                | Memo::Doors(_)
                | Memo::DamageTaken(_)
                | Memo::Damaged
                | Memo::NoncombatDamaged
                | Memo::CombatDamagedCreature
                | Memo::DamagedAnotherCreature
                | Memo::Resolutions(..)
                | Memo::AbilityUsedThisTurn(_)
                | Memo::AbilityTriggered { .. }
                | Memo::CastFromGraveyard(_)
                | Memo::ClassLevel(_)
                | Memo::Modes(_)
                | Memo::ColorsSpent(_)
                | Memo::ManaSpent(_)
                | Memo::ColorSpent(_, _)
                | Memo::ManaSpentFrom(_, _)
                | Memo::NumberForSpell(_)
                | Memo::ConvokedBy(_)
                | Memo::EmergeToughness(_)
                | Memo::DelvedKeywords(_)
                | Memo::DelvedHexproof(_)
                | Memo::LastDrawn
                | Memo::Drawn
                | Memo::DiscardedOn { .. }
                | Memo::LorePutBy(_)
                | Memo::TargetedBy(_)
                | Memo::LoyaltyExtra(_)
                | Memo::AlsoExertedBy(_)
                | Memo::Solved
                | Memo::Sector(_)
                | Memo::Attraction(_)
                | Memo::WorldRank(_)
                | Memo::Monstrous
                | Memo::AttackedBattle
                | Memo::DealtCombatDamage
                | Memo::Marks(_)
                | Memo::CombatBand(_)
                | Memo::LeftRight(_)
                | Memo::Prepared(_)
                | Memo::Cast
                | Memo::Convoked(_)
                | Memo::ChosenAsEntered(_)
                | Memo::WasAttachedTo(_)
                | Memo::CrewedBy(_)
                | Memo::CrewedByKinds(_)
                | Memo::SacrificedWith(_)
                | Memo::BuriedWith(_)
                | Memo::ExiledFaceDownWith(_)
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
                | Memo::PutIntoGraveyardThisCombat
                | Memo::BlockedThisTurn
                | Memo::CameUnderControlThisTurn
                | Memo::DeclaredThisCombat
                | Memo::PutIntoGraveyardThisTurn(_)
                | Memo::CombatDamaged(_)
                | Memo::DamagedPlayers(_)
                | Memo::AttackedOrBlockedSinceUpkeep(_)
                | Memo::InBlockSinceUpkeep(_)
                | Memo::Attacks(..)
                | Memo::RecentAttacks(..)
                | Memo::TurnsAttacked(..)
                | Memo::Met(..)
                | Memo::EnteredSinceTurnOf(_)
                | Memo::CostAttackedPlayer(_)
                | Memo::CostAttackedPlaneswalker(_)
                | Memo::PairedWith(_)
                | Memo::LastExiled(_)
                | Memo::PairedUnder(_)
                | Memo::CreatedBy(_)
                | Memo::RingBearer(_)
                | Memo::Protector(_)
                | Memo::Manifested
                | Memo::CraftMaterial
                | Memo::ExiledByAbilityOf(_)
                | Memo::ExiledBeforeShuffle(_)
                | Memo::TurnedFaceDown
                | Memo::CastFrom(_)
                | Memo::EnteredFrom(_)
                | Memo::Spliced(_)
                | Memo::Kicked(_)
                | Memo::Devoured(_)
                | Memo::DevouredMatching(_)
                | Memo::Mutated(_)
                | Memo::GiftTo(_)
                | Memo::AbilityUsedOnce(_)
                | Memo::ModeChosen { .. }
                | Memo::CastRank(..)
                | Memo::CastOrdinal(..)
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
                | Memo::CastThisTurn(..)
                | Memo::FirstEntry(..)
                | Memo::FirstEntryLastTurn(..)
                | Memo::ModeChosenThisTurn { .. }
                | Memo::ReducedWith(_) => None,
            })
            .unwrap_or_else(|| super::Link::to(self.object_ref(slot)));
        let mut together = Bitboard::single(slot);
        if leader.is(self.object_ref(leader.slot)) && self.object(leader.slot).zone == Zone::Exile {
            together.insert(leader.slot);
        }
        for e in pile {
            if e.memo == Memo::ExiledFromPileOf(leader) {
                together.insert(e.slot);
            }
        }
        together
    }

    /// The cards still in exile that were exiled face down in the same event as the card in
    /// `slot`, that card among them: the pile it was put in (see [CR 406.4]): "Face-down cards in
    /// exile should be kept in separate piles based on when they were exiled and how they were
    /// exiled." `slot` alone where nothing else was exiled with it. Only a game in which a
    /// player chooses among such piles keeps them ([`crate::table::Capability::ProcessesExiled`]).
    ///
    /// [CR 406.4]: https://yawgatog.com/resources/magic-rules/#R4064
    #[cold]
    #[inline(never)]
    pub fn exiled_face_down_with(&self, slot: L::Slot) -> Bitboard<L::Slot> {
        let first = (self.memos.of(Kinds::CONVOKED).iter()).find_map(|e| {
            if let Memo::ExiledFaceDownWith(first) = e.memo {
                (e.slot == slot).then_some(first)
            } else {
                None
            }
        });
        first.map_or(Bitboard::single(slot), |first| {
            (self.memos).remembering(Kinds::CONVOKED, Memo::ExiledFaceDownWith(first))
        })
    }

    /// The slot of the permanent that the card in `card` is part of: `card` itself, unless it is
    /// under a merged or melded permanent.
    #[inline]
    pub fn permanent_of(&self, card: L::Slot) -> L::Slot {
        let under = self.has_piles().then(|| {
            (self.memos.of(Kinds::PART_OF).iter()).find_map(|e| {
                if let Memo::PartOf(onto) = e.memo
                    && e.slot == card
                {
                    return Some(onto);
                }
                None
            })
        });
        under.flatten().unwrap_or(card)
    }

    /// The cards of the merged permanent in `slot` other than the one in its own slot, in the
    /// order they merged ([`Memo::PartOf`]): none for any other permanent. With no merged
    /// permanent in the game, one AND.
    #[inline]
    pub fn pile(&self, slot: L::Slot) -> impl Iterator<Item = L::Slot> + '_ {
        self.memos
            .of(Kinds::PART_OF)
            .iter()
            .filter(move |e| e.memo == Memo::PartOf(slot))
            .map(|e| e.slot)
    }

    /// Adds one to the times the permanent in `slot` has mutated ([`State::times_mutated`]).
    pub(crate) fn remember_mutated(&mut self, slot: L::Slot) -> Result<(), Full> {
        for e in self.memos.entries.as_mut_slice() {
            if e.slot == slot
                && let Memo::Mutated(times) = &mut e.memo
            {
                *times = times.checked_add(L::Count::ONE).ok_or_else(Full::here)?;
                return Ok(());
            }
        }
        self.remember(slot, Memo::Mutated(L::Count::ONE))
    }

    /// The number of times the permanent in `slot` has mutated: how many mutating creature
    /// spells have merged with it, over or under. The merged permanent stays the same object
    /// (see CR 731.2c), so the number goes on while it is on the battlefield, also while it is a
    /// copy of something else. Zero for a token that is a copy of it, and for a melded permanent
    /// that has not mutated. With no memo of its kind in the game, one AND.
    #[inline]
    pub fn times_mutated(&self, slot: L::Slot) -> L::Count {
        let times = |memo| {
            if let Memo::Mutated(times) = memo {
                Some(times)
            } else {
                None
            }
        };
        self.memos
            .find(Kinds::X, slot, times)
            .unwrap_or(L::Count::ZERO)
    }
}
