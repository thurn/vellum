//! Combat bands in the memo store, and what the creature a cost returned was attacking.
//!
//! Implements: CR 702.22e, CR 702.22f

use super::{Kinds, Link, Memo, Memos};
use crate::fit::Misfit;
use crate::fixed::Full;
use crate::ids::SlotId as _;
use crate::layout::{Layout, Queue as _};
use crate::object::AttackTarget;
use crate::state::{State, Zone};

impl<L: Layout> State<L> {
    /// The declared bands, represented by one record per member in the fixed Memos queue.
    /// Each pair contains a member and the ID shared by all members of its band.
    pub fn band_members(&self) -> impl Iterator<Item = (L::Slot, L::Slot)> + '_ {
        self.memos.of(Kinds::COMBAT_BAND).iter().filter_map(|e| {
            if let Memo::CombatBand(band) = e.memo {
                Some((e.slot, band))
            } else {
                None
            }
        })
    }

    /// The declared band of an attacker, if any.
    pub fn combat_band(&self, member: L::Slot) -> Option<L::Slot> {
        self.band_members()
            .find_map(|(slot, band)| (slot == member).then_some(band))
    }

    /// Whether `slot` is `member` or an attacker in the band `member` is in now: "this creature and
    /// creatures banded with this creature". Its band outlasts banding, and a creature removed
    /// from combat is in none (see [CR 702.22e], see [CR 702.22f]).
    ///
    /// [CR 702.22e]: https://yawgatog.com/resources/magic-rules/#R70222e
    /// [CR 702.22f]: https://yawgatog.com/resources/magic-rules/#R70222f
    pub fn is_banded_with(&self, slot: L::Slot, member: L::Slot) -> bool {
        slot == member
            || (self.combat_band(member)).is_some_and(|band| self.combat_band(slot) == Some(band))
    }

    /// Removes a member from its band, or ends all bands when combat ends, with the labels of the
    /// "left" and "right" piles ([`Memo::LeftRight`]), which last "this combat".
    /// Under [CR 702.22e], "Once an attacking band has been announced, it lasts for the
    /// rest of combat". Under [CR 702.22f], "An attacking creature that’s removed from
    /// combat is also removed from the band it was in." A zone change also ends its memo.
    ///
    /// [CR 702.22e]: https://yawgatog.com/resources/magic-rules/#R70222e
    /// [CR 702.22f]: https://yawgatog.com/resources/magic-rules/#R70222f
    #[inline]
    pub(crate) fn forget_combat_bands(&mut self, member: Option<L::Slot>) {
        if self.memos.kinds.0 & Kinds::COMBAT_BAND != 0 {
            self.end_combat_bands(member);
        }
    }

    #[cold]
    #[inline(never)]
    fn end_combat_bands(&mut self, member: Option<L::Slot>) {
        let done = self.memos.end(|e| match member {
            Some(slot) => slot != e.slot || !matches!(e.memo, Memo::CombatBand(_)),
            None => !matches!(e.memo, Memo::CombatBand(_) | Memo::LeftRight(_)),
        });
        self.settle_ended(done);
    }
}

impl<L: Layout> State<L> {
    /// Reads combat damage by the original source, including one sacrificed as a cost.
    /// See CR 608.2h, "the effect uses the object’s last known information."
    #[cold]
    #[inline(never)]
    pub fn combat_damaged_by(&self, source: crate::state::ObjectRef<L>) -> crate::PlayerSet {
        if self.is_current(source) {
            return self.combat_damaged(source.slot);
        }
        self.last_known(source)
            .map_or(crate::PlayerSet::NOBODY, |row| {
                row.damaged_and_bearer.combat()
            })
    }

    /// Records a declaration on this incarnation. Removal from combat (see CR 506.4)
    /// leaves the declaration intact, but changing zones ends the memo (see CR 400.7).
    ///
    /// # Errors
    ///
    /// Returns [`Full`] when the memo store has no room.
    #[cold]
    #[inline(never)]
    pub fn remember_declaration(&mut self, slot: L::Slot) -> Result<(), Full> {
        if self.declared_this_combat(slot) {
            return Ok(());
        }
        self.remember(slot, Memo::DeclaredThisCombat)
    }

    /// Whether this object was declared as an attacker or blocker in the current combat.
    pub fn declared_this_combat(&self, slot: L::Slot) -> bool {
        self.memos
            .has(Kinds::USED_THIS_TURN, slot, Memo::DeclaredThisCombat)
    }

    /// An additional combat begins without declarations from the previous one.
    #[cold]
    #[inline(never)]
    pub(crate) fn forget_declarations(&mut self) {
        let done = self.memos.end(|e| e.memo != Memo::DeclaredThisCombat);
        self.settle_ended(done);
    }

    /// Records that `slot` was declared as an attacker or blocker since each player's last upkeep
    /// ended (see CR 508.4, see CR 509.1g).
    ///
    /// # Errors
    ///
    /// Returns [`Full`] when the memo store has no room.
    #[cold]
    #[inline(never)]
    pub fn remember_attacked_or_blocked_since_upkeep(&mut self, slot: L::Slot) -> Result<(), Full> {
        let all = self.players();
        if self.memos.kinds.0 & Kinds::USED_THIS_TURN != 0 {
            let mut updated = false;
            for e in self.memos.entries.as_mut_slice() {
                if e.slot == slot
                    && let Memo::AttackedOrBlockedSinceUpkeep(players) = &mut e.memo
                {
                    *players = all;
                    updated = true;
                }
            }
            if updated {
                return Ok(());
            }
        }
        self.remember(slot, Memo::AttackedOrBlockedSinceUpkeep(all))
    }

    /// Whether `slot` was declared as an attacker or blocker since `player`'s last upkeep ended.
    #[cold]
    #[inline(never)]
    pub fn attacked_or_blocked_since_upkeep(
        &self,
        slot: L::Slot,
        player: crate::ids::Seat,
    ) -> bool {
        self.memos
            .find(Kinds::USED_THIS_TURN, slot, |memo| {
                if let Memo::AttackedOrBlockedSinceUpkeep(players) = memo {
                    players.contains(player).then_some(())
                } else {
                    None
                }
            })
            .is_some()
    }

    /// Clears `player` from every creature's attacked-or-blocked-since-upkeep memo as `player`'s
    /// upkeep ends.
    #[cold]
    #[inline(never)]
    pub fn clear_attacked_or_blocked_since_upkeep(&mut self, player: crate::ids::Seat) {
        if self.memos.kinds.0 & Kinds::USED_THIS_TURN == 0 {
            return;
        }
        let mut any_empty = false;
        for e in self.memos.entries.as_mut_slice() {
            if let Memo::AttackedOrBlockedSinceUpkeep(players) = &mut e.memo {
                players.remove(player);
                if players.is_empty() {
                    any_empty = true;
                }
            }
        }
        if any_empty {
            let done = self.memos.end(|e| {
                !matches!(e.memo, Memo::AttackedOrBlockedSinceUpkeep(players) if players.is_empty())
            });
            self.settle_ended(done);
        }
    }

    /// Has the card in `card`, in its owner's hand, remember what `target` names: what a
    /// creature returned to pay the cost of the card's ability was attacking, which that
    /// ability puts the card onto the battlefield attacking (see [CR 702.49c]): "The creature
    /// put onto the battlefield with the ninjutsu ability enters attacking the same player,
    /// planeswalker, or battle as the creature that was returned to its owner's hand." It
    /// replaces what an earlier activation had the card remember: the latest activation's
    /// ability is the first to resolve. A creature attacking a planeswalker that was removed
    /// from combat attacks nothing, and the card remembers nothing.
    ///
    /// [CR 702.49c]: https://yawgatog.com/resources/magic-rules/#R70249c
    #[cold]
    #[inline(never)]
    pub fn remember_cost_attacked(
        &mut self,
        card: L::Slot,
        target: AttackTarget<L>,
    ) -> Result<(), Full> {
        if self.memos.kinds.0 & Kinds::COST_ATTACKED != 0 {
            let done = self.memos.end(|e| {
                !(e.slot == card
                    && matches!(
                        e.memo,
                        Memo::CostAttackedPlayer(_) | Memo::CostAttackedPlaneswalker(_)
                    ))
            });
            self.settle_ended(done);
        }
        let memo = match target {
            AttackTarget::Player(player) => Memo::CostAttackedPlayer(player),
            // A battle is remembered as a planeswalker is, by a link to the permanent, and read
            // back as a battle while it is one.
            AttackTarget::Planeswalker(walker) | AttackTarget::Battle(walker) => {
                Memo::CostAttackedPlaneswalker(Link::to(self.object_ref(walker)))
            }
            AttackTarget::Removed | AttackTarget::RemovedPlaneswalker(_) => return Ok(()),
        };
        self.remember(card, memo)
    }

    /// What the card in `card` remembers its ability's cost's creature was attacking
    /// ([`State::remember_cost_attacked`]): a player, or a planeswalker that is still the
    /// same object on the battlefield. `None` if it remembers nothing, or a planeswalker that
    /// has left (see CR 508.4a).
    #[inline]
    pub fn cost_attacked(&self, card: L::Slot) -> Option<AttackTarget<L>> {
        self.memos
            .find(Kinds::COST_ATTACKED, card, |memo| match memo {
                Memo::CostAttackedPlayer(player) => Some(AttackTarget::Player(player)),
                Memo::CostAttackedPlaneswalker(link) => self.linked_defender(link),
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
                | Memo::PartOf(_)
                | Memo::ExileViewers(_)
                | Memo::FaceDownUnder(_)
                | Memo::LeftPileOf(_)
                | Memo::ExiledFaceDownWith(_)
                | Memo::Morphed
                | Memo::TurnsUpWhenUsed
                | Memo::Holds(_)
                | Memo::TributePaid
                | Memo::Doors(_)
                | Memo::Cast(_)
                | Memo::ClassLevel(_)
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
                | Memo::DamageTaken(_)
                | Memo::Damaged
                | Memo::NoncombatDamaged
                | Memo::CombatDamagedCreature
                | Memo::DamagedAnotherCreature
                | Memo::Resolutions(..)
                | Memo::AbilityUsedThisTurn(_)
                | Memo::AbilityTriggered { .. }
                | Memo::CastFromGraveyard(_)
                | Memo::ManaSpent(_)
                | Memo::ColorSpent(_, _)
                | Memo::ManaSpentFrom(_, _)
                | Memo::NumberForSpell(_)
                | Memo::ConvokedBy(_)
                | Memo::EmergeToughness(_)
                | Memo::DelvedKeywords(_)
                | Memo::DelvedHexproof(_)
                | Memo::ControlledBy(_)
                | Memo::OwesSacrifice(..)
                | Memo::PutOntoBattlefieldBy(_)
                | Memo::Convoked(_)
                | Memo::ChosenAsEntered(_)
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
                | Memo::Modes(_)
                | Memo::ColorsSpent(_)
                | Memo::LastDrawn
                | Memo::Drawn
                | Memo::DiscardedOn { .. }
                | Memo::LorePutBy(_)
                | Memo::TargetedBy(_)
                | Memo::LoyaltyExtra(_)
                | Memo::AlsoExertedBy(_)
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
    }
}

impl<L: Layout> State<L> {
    /// A new permanent in the same slot is a different defender (see CR 400.7).
    fn linked_defender(&self, link: Link<L>) -> Option<AttackTarget<L>> {
        (link.is(self.object_ref(link.slot)) && self.object(link.slot).zone == Zone::Battlefield)
            .then(|| self.attacked_permanent(link.slot))
    }

    /// What attacking the permanent in `slot` is: a battle while it is one, and otherwise a
    /// planeswalker.
    #[inline]
    fn attacked_permanent(&self, slot: L::Slot) -> AttackTarget<L> {
        if self
            .derived(slot)
            .types
            .contains(vellum_card::Types::BATTLE)
        {
            AttackTarget::Battle(slot)
        } else {
            AttackTarget::Planeswalker(slot)
        }
    }
}

impl<L: Layout> Memos<L> {
    /// A band ID can still name a slot after its first member leaves combat.
    /// Check that it can be carried over even when the slot is now empty.
    pub(super) fn combat_fits<M: Layout>(&self) -> Result<(), Misfit> {
        for entry in self.of(Kinds::COMBAT_BAND) {
            if let Memo::CombatBand(band) = entry.memo
                && band.to::<M::Slot>().is_none()
            {
                return Err(Misfit::IndexTooWide {
                    index: band.index(),
                });
            }
        }
        Ok(())
    }
}
