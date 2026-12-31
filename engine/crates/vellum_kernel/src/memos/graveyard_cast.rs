//! Ability uses, resolutions, damage history and graveyard casting permissions.
//! Implements: none. Stores the history of each object for the rules to read.

use std::hash::{Hash, Hasher};

use crate::fit::Misfit;
use crate::ids::{Seat, SlotId};
use crate::layout::{Number, Small};
use crate::relayout::slot;
use crate::static_ability::Inputs;
use vellum_card::ObjectAbility;
use vellum_card::Zone;

use super::{Bitboard, Full, Kinds, Layout, Memo, Queue, State};
use crate::object::ObjectRef;
use crate::player_set::PlayerSet;

/// The ability of a permanent that a use memo ([`Memo::AbilityUsedThisTurn`],
/// [`Memo::AbilityUsedOnce`]) names, in two bytes of alignment 1 in [`Small`], so an entry of
/// its store stays 4 bytes. It tells apart every kind of [`ObjectAbility`]: an own ability, one granted
/// by another object, one of a card under a merged permanent and one lent from another card
/// can each be at the same index, and each has its own activation limit (see [CR 602.5b]):
/// "If an activated ability has a restriction on its use ... the restriction continues to
/// apply to that object even if its controller changes."
///
/// The first byte says the kind and the second field the index. An own ability is kind 0 and
/// its index, and hashes as that index alone, as before other kinds were told apart. A lent
/// ability's index is the slot of the object that lends it, whose number differs between
/// layouts, so the key belongs to one layout and [`AbilityKey::relayout`] takes it to another.
///
/// [CR 602.5b]: https://yawgatog.com/resources/magic-rules/#R6025b
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AbilityKey<L: Layout = Small> {
    kind: u8,
    index: L::Index,
}

impl<L: Layout> AbilityKey<L> {
    /// The kind byte of an ability granted by another object.
    const GRANTED: u8 = 1;
    /// The kind byte of an ability an effect gave a card that is no permanent.
    const CARD_GRANT: u8 = 2;
    /// The kind byte of a lent ability named by its place among those lent now, whose donor is
    /// not known ([`AbilityKey::of`]).
    const LENT_NOW: u8 = 3;
    /// The kind byte of a step of a lent ability's way to its borrower, which its slot is the
    /// index of ([`AbilityKey::step`]).
    const STEP: u8 = 4;
    /// The kind byte that ends such a way ([`AbilityKey::end`]).
    const END: u8 = 5;
    /// The kind byte, below the seat, of an ability of a card under a merged permanent as one
    /// player uses it ([`AbilityKey::used_by`]).
    const MERGED_FOR_PLAYER: u8 = 6;
    /// The kind bit of an ability of a card under a merged permanent; its place in the pile
    /// takes the low six bits.
    const MERGED: u8 = 0x40;
    /// The kind bit of a lent ability; which ability of the object that lends it takes the low
    /// seven bits ([`AbilityKey::lent_by`]).
    const LENT: u8 = 0x80;

    /// The key with this kind and index. An index is a byte or a slot of the layout, and
    /// [`Layout::Index`] holds either.
    #[inline]
    fn new(kind: u8, index: usize) -> Self {
        let Ok(index) = L::Index::try_from(index) else {
            unreachable!("an index holds a byte and every slot of its layout")
        };
        AbilityKey { kind, index }
    }

    /// The key of an ability that a stack entry or a trigger names by the byte its face gives
    /// it: an own ability's index, or 128 more than a grant's ([`vellum_card::FaceAbility::number`]). It
    /// is the key of the own ability at that index.
    #[inline]
    pub fn numbered(number: u8) -> Self {
        Self::new(0, usize::from(number))
    }

    /// The number of the ability its face gives it, for an own ability
    /// ([`AbilityKey::numbered`]), whether the key is of its use by the object or by one player
    /// ([`AbilityKey::used_by`]).
    pub(super) fn own(self) -> Option<u8> {
        // Above the kind are a player's seat, and the bits of a merged or a lent ability.
        let kind = self.kind & (Self::MERGED | Self::LENT | 0b111);
        if kind == 0 {
            u8::try_from(Into::<usize>::into(self.index)).ok()
        } else {
            None
        }
    }

    /// This key of an own ability with the number `number` in place of its own, for the same
    /// player if it is of one player's use.
    pub(super) fn renumbered(self, number: u8) -> Self {
        Self::new(self.kind, usize::from(number))
    }

    /// The key of a lent ability by the object that lends it and which of its abilities it is, as
    /// that object's own use of it is told apart. The ability is in the low seven bits of the
    /// kind: a granted one above the 64 own abilities a face may have, and one of a card under a
    /// merged permanent 16 places above those of the card over it. The slot is the index.
    pub(crate) fn lent_by(donor: L::Slot, ability: ObjectAbility) -> Self {
        Self::new(Self::LENT | Self::of_donor(ability), donor.index())
    }

    /// The key of one object on the way of an ability that was lent on by a permanent that was
    /// lent it: first the donor whose ability it is, then each permanent that lent it on. Keys of
    /// this kind name an ability only together, with [`AbilityKey::end`] after them.
    pub(crate) fn step(slot: L::Slot) -> Self {
        Self::new(Self::STEP, slot.index())
    }

    /// The key after the steps of a lent ability's way: which of the first step's abilities it
    /// is, as [`AbilityKey::lent_by`] numbers them.
    pub(crate) fn end(ability: ObjectAbility) -> Self {
        Self::new(Self::END, usize::from(Self::of_donor(ability)))
    }

    /// Whether another key follows this one in the name of an ability ([`AbilityKey::step`]).
    pub(super) fn is_step(self) -> bool {
        self.kind == Self::STEP
    }

    /// Which of a donor's abilities `ability` is, in seven bits.
    fn of_donor(ability: ObjectAbility) -> u8 {
        match ability {
            ObjectAbility::Own(i) => i.get() & 0x3f,
            ObjectAbility::Merged(place, i) => {
                (place.wrapping_add(1).wrapping_mul(16)).wrapping_add(i.get()) & 0x3f
            }
            // Only a permanent lends an ability it was granted, and no permanent has one that an
            // effect gave to a card ([`ObjectAbility::CardGrant`]).
            ObjectAbility::Granted(k) | ObjectAbility::Lent(_, k) | ObjectAbility::CardGrant(k) => {
                0x40 | (k & 0x3f)
            }
        }
    }

    /// The key of an ability of an object, as a decision to activate it names it. The rules ask
    /// [`State::used_this_turn`], which names a lent ability by its donor.
    #[inline]
    pub fn of(ability: ObjectAbility) -> Self {
        let (kind, index) = match ability {
            ObjectAbility::Own(i) => (0, i.get()),
            ObjectAbility::Granted(k) => (Self::GRANTED, k),
            ObjectAbility::Merged(place, i) => {
                debug_assert!(place < Self::MERGED, "a pile of at most 64 cards");
                (Self::MERGED | (place & (Self::MERGED - 1)), i.get())
            }
            ObjectAbility::Lent(_, k) => (Self::LENT_NOW, k),
            ObjectAbility::CardGrant(k) => (Self::CARD_GRANT, k),
        };
        Self::new(kind, usize::from(index))
    }

    /// The key of the permanent's ability that this key names, as `player` alone uses it: "You
    /// can't cast more than one spell this way each turn" is of the permanent's controller, and a
    /// player who gains control of it that turn has not used it (see [CR 109.5]). The seat, counted
    /// from 1, takes the three bits above those of the kind. An ability of a card under a merged
    /// permanent, whose place takes those bits, is [`AbilityKey::MERGED_FOR_PLAYER`] with the place
    /// and the ability in the index, four bits each. No lent ability has such a limit.
    ///
    /// [CR 109.5]: https://yawgatog.com/resources/magic-rules/#R1095
    #[must_use]
    pub fn used_by(self, player: Seat) -> Self {
        debug_assert!(self.kind & Self::LENT == 0, "a lent ability");
        let seat = (player.get() + 1) << 3;
        if self.kind & Self::MERGED == 0 {
            return AbilityKey {
                kind: self.kind | seat,
                index: self.index,
            };
        }
        let place = usize::from(self.kind & (Self::MERGED - 1));
        let ability: usize = self.index.into();
        Self::new(
            Self::MERGED_FOR_PLAYER | seat,
            (place & 0xf) << 4 | ability & 0xf,
        )
    }

    /// The slot of the object that lends the ability, for a lent one, or the object a step names.
    fn donor(self) -> Option<L::Slot> {
        (self.kind & Self::LENT != 0 || self.is_step())
            .then(|| L::Slot::from_index(self.index.into()))
    }

    /// Whether layout `M` has a slot for the object that lends the ability. That object may have
    /// left the game since, so the check of the game's objects does not cover it.
    pub(super) fn fits<M: Layout>(self) -> Result<(), Misfit> {
        match self.donor() {
            Some(donor) if donor.to::<M::Slot>().is_none() => Err(Misfit::PoolTooSmall {
                slots: M::Slot::COUNT - M::Slot::POOL,
            }),
            _ => Ok(()),
        }
    }

    /// The key of the same ability in layout `M`: a donor keeps its place, not its number.
    pub(super) fn relayout<M: Layout>(self) -> AbilityKey<M> {
        let index = match self.donor() {
            Some(donor) => slot::<_, M::Slot>(donor).index(),
            None => self.index.into(),
        };
        AbilityKey::new(self.kind, index)
    }
}

/// An own ability hashes as its index alone, one byte in [`Small`] as the memo's `u8` was, so
/// the hash of a game with no granted, merged or lent limit is unchanged.
impl<L: Layout> Hash for AbilityKey<L> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        if self.kind != 0 {
            self.kind.hash(state);
        }
        self.index.hash(state);
    }
}

impl<L: Layout> State<L> {
    /// Whether the permanent in `slot` has used its permission to cast a spell from a
    /// graveyard this turn ([`Memo::CastFromGraveyard`]). In a game where no permanent has,
    /// one AND.
    #[inline]
    pub fn cast_from_graveyard_this_turn(&self, slot: L::Slot) -> bool {
        (self.memos).has(Kinds::USED_THIS_TURN, slot, Memo::CastFromGraveyard(None))
    }

    /// Whether the permanent in `slot` has used its permission to play a card of the card type
    /// numbered `card_type` from a graveyard this turn ([`Memo::CastFromGraveyard`]).
    #[inline]
    pub fn graveyard_type_used(&self, slot: L::Slot, card_type: u8) -> bool {
        self.memos.has(
            Kinds::USED_THIS_TURN,
            slot,
            Memo::CastFromGraveyard(Some(card_type)),
        )
    }

    /// Whether this ability of the permanent has been used this turn.
    pub fn ability_used_this_turn(&self, slot: L::Slot, ability: AbilityKey<L>) -> bool {
        self.memos.has(
            Kinds::USED_THIS_TURN,
            slot,
            Memo::AbilityUsedThisTurn(ability),
        )
    }

    /// Records that the permanent used the ability this turn, for the first time.
    pub fn mark_ability_used(
        &mut self,
        slot: L::Slot,
        ability: AbilityKey<L>,
    ) -> Result<(), crate::fixed::Full> {
        debug_assert!(!self.ability_used_this_turn(slot, ability));
        self.remember(slot, Memo::AbilityUsedThisTurn(ability))
    }

    /// How many times this turn an ability of the permanent, printed on `card` as its ability
    /// `ability`, has triggered, for one that triggers only so many times each turn
    /// ([`Memo::AbilityTriggered`]).
    pub fn triggered_this_turn(&self, slot: L::Slot, card: L::Card, ability: u8) -> u64 {
        let memo = Memo::AbilityTriggered { card, ability };
        (self.memos.of(Kinds::USED_THIS_TURN).iter())
            .filter(|e| e.slot == slot && e.memo == memo)
            .fold(0, |n, _| n + 1)
    }

    /// Records that the ability triggered once more this turn ([`State::triggered_this_turn`]).
    ///
    /// # Errors
    ///
    /// If the memo store has no room.
    pub fn note_triggered(
        &mut self,
        slot: L::Slot,
        card: L::Card,
        ability: u8,
    ) -> Result<(), Full> {
        self.remember(slot, Memo::AbilityTriggered { card, ability })
    }

    /// Records that the permanent began to activate an ability that asks whether it was activated
    /// `most` times or more this turn ([`vellum_card::Condition::ActivatedAtLeastThisTurn`]), which
    /// [`State::triggered_this_turn`] then counts: no ability both triggers and is activated. Past
    /// `most` it writes nothing, since the answer no longer changes.
    ///
    /// # Errors
    ///
    /// If the memo store has no room.
    #[cold]
    #[inline(never)]
    pub fn note_activation(
        &mut self,
        slot: L::Slot,
        card: L::Card,
        ability: u8,
        most: u8,
    ) -> Result<(), Full> {
        if self.triggered_this_turn(slot, card, ability) >= u64::from(most) {
            return Ok(());
        }
        self.note_triggered(slot, card, ability)
    }

    /// Whether this ability of the permanent, one that can be activated only once, as an
    /// exhaust or power-up ability, has been activated since the object came to be
    /// ([`Memo::AbilityUsedOnce`]).
    pub fn ability_used_once(&self, slot: L::Slot, ability: AbilityKey<L>) -> bool {
        self.memos
            .has(Kinds::USED_THIS_TURN, slot, Memo::AbilityUsedOnce(ability))
    }

    /// Records that the permanent began to activate the ability that can be activated only
    /// once. The memo ends with the object, not with the turn.
    pub fn mark_ability_used_once(
        &mut self,
        slot: L::Slot,
        ability: AbilityKey<L>,
    ) -> Result<(), crate::fixed::Full> {
        self.remember(slot, Memo::AbilityUsedOnce(ability))
    }

    /// How many uses that `name` names the memos of the object in `slot` hold: one key, or
    /// the steps and the end of a loan that came through other permanents, which lie one after
    /// another ([`State::mark_limited_use`]). `once` asks for a use since the object came to be
    /// ([`Memo::AbilityUsedOnce`]), and otherwise for one this turn.
    pub(crate) fn memos_name_uses(&self, slot: L::Slot, once: bool, name: &[AbilityKey<L>]) -> u64 {
        let used = (self.memos.of(Kinds::USED_THIS_TURN).iter())
            .filter(|e| e.slot == slot)
            .filter_map(|e| {
                if let Memo::AbilityUsedOnce(key) = e.memo {
                    once.then_some(key)
                } else if let Memo::AbilityUsedThisTurn(key) = e.memo {
                    (!once).then_some(key)
                } else {
                    None
                }
            });
        // How many keys of the name now read agree with `name`, or none once one doesn't.
        let mut agreed = Some(0);
        let mut count = 0;
        for key in used {
            agreed = agreed
                .filter(|&at| name.get(at) == Some(&key))
                .map(|at| at + 1);
            if !key.is_step() {
                if agreed == Some(name.len()) {
                    count += 1;
                }
                agreed = Some(0);
            }
        }
        count
    }

    /// Whether this permanent was dealt damage since the turn began.
    pub fn was_damaged(&self, slot: L::Slot) -> bool {
        self.memos.has(Kinds::USED_THIS_TURN, slot, Memo::Damaged)
    }

    /// Whether this permanent was dealt damage other than combat damage since the turn began, in a
    /// game with a card that asks ([`Memo::NoncombatDamaged`]).
    pub fn was_dealt_noncombat_damage(&self, slot: L::Slot) -> bool {
        (self.memos).has(Kinds::USED_THIS_TURN, slot, Memo::NoncombatDamaged)
    }

    /// Whether this permanent dealt combat damage to a creature since the turn began, in a game with
    /// a card that asks ([`Memo::CombatDamagedCreature`]).
    pub fn combat_damaged_creature(&self, slot: L::Slot) -> bool {
        (self.memos).has(Kinds::USED_THIS_TURN, slot, Memo::CombatDamagedCreature)
    }

    /// Whether this permanent dealt damage to another creature since the turn began, in a game with
    /// a card that asks ([`Memo::DamagedAnotherCreature`]).
    pub fn damaged_another_creature(&self, slot: L::Slot) -> bool {
        (self.memos).has(Kinds::USED_THIS_TURN, slot, Memo::DamagedAnotherCreature)
    }

    /// How much damage this permanent was dealt this turn, in a game with a card that asks
    /// ([`Memo::DamageTaken`]). With no memo of the turn in the game, one AND.
    #[inline]
    pub fn damage_taken(&self, slot: L::Slot) -> L::Count {
        self.memos
            .find(Kinds::USED_THIS_TURN, slot, |memo| {
                if let Memo::DamageTaken(amount) = memo {
                    Some(amount)
                } else {
                    None
                }
            })
            .unwrap_or_default()
    }

    /// Adds `amount`, more than 0, to the damage the permanent in `slot` was dealt this turn
    /// ([`Memo::DamageTaken`]).
    ///
    /// # Errors
    ///
    /// The total or the memo store is full.
    #[cold]
    #[inline(never)]
    pub fn remember_damage_taken(&mut self, slot: L::Slot, amount: L::Count) -> Result<(), Full> {
        for e in self.memos.entries.as_mut_slice() {
            if e.slot == slot
                && let Memo::DamageTaken(total) = &mut e.memo
            {
                *total = total.checked_add(amount).ok_or_else(Full::here)?;
                return Ok(());
            }
        }
        self.remember(slot, Memo::DamageTaken(amount))
    }

    /// The number of resolutions of this ability of this permanent this turn.
    pub fn resolutions(&self, slot: L::Slot, key: u8) -> L::Count {
        self.memos
            .find(Kinds::USED_THIS_TURN, slot, |memo| {
                if let Memo::Resolutions(k, n) = memo {
                    (k == key).then_some(n)
                } else {
                    None
                }
            })
            .unwrap_or_default()
    }

    /// Includes this resolution in the count carried by each instance of the same ability.
    /// See [CR 113.7a]: "Once activated or triggered, an ability exists on the stack
    /// independently of its source." The memo supplies the initial count to new triggers.
    /// Those already on the stack keep counting together even if the permanent has left.
    ///
    /// # Errors
    ///
    /// The count or the memo store is full.
    ///
    /// [CR 113.7a]: https://yawgatog.com/resources/magic-rules/#R1137a
    pub fn count_resolution(
        &mut self,
        entry: &mut crate::state::StackEntry<L>,
    ) -> Result<(), super::Full> {
        use crate::state::StackItem;
        if let StackItem::Activated { of, .. } = entry.item {
            return self.count_activated_resolution(of);
        }
        let StackItem::Triggered { of, info } = &mut entry.item else {
            return Ok(());
        };
        let Some(source) = of.source else {
            return Ok(());
        };
        let key = of.ability.number();
        let n = info
            .amount
            .checked_add(1.into())
            .ok_or_else(super::Full::here)?;
        info.amount = n;
        for waiting in self.stack.as_mut_slice() {
            if let StackItem::Triggered { of: other, info } = &mut waiting.item
                && other.source == Some(source)
                && other.ability == of.ability
            {
                info.amount = n;
            }
        }
        if self.permanent(source).is_none() {
            return Ok(());
        }
        self.set_resolutions(source.slot, key, n)
    }

    /// [`State::count_resolution`] of an activated ability, whose stack object carries no count:
    /// the permanent remembers it, and it is read from there as the ability resolves. A source
    /// that has left is a new object, which has resolved nothing.
    fn count_activated_resolution(
        &mut self,
        of: crate::state::AbilityRef<L>,
    ) -> Result<(), super::Full> {
        let Some(source) = of.source.filter(|&source| self.permanent(source).is_some()) else {
            return Ok(());
        };
        let key = crate::state::TriggeredAbility::of(of.ability).number();
        let n = self
            .resolutions(source.slot, key)
            .checked_add(1.into())
            .ok_or_else(super::Full::here)?;
        self.set_resolutions(source.slot, key, n)
    }

    fn set_resolutions(&mut self, slot: L::Slot, key: u8, n: L::Count) -> Result<(), super::Full> {
        for e in self.memos.entries.as_mut_slice() {
            if e.slot == slot
                && let Memo::Resolutions(k, count) = &mut e.memo
                && *k == key
            {
                *count = n;
                return Ok(());
            }
        }
        self.remember(slot, Memo::Resolutions(key, n))
    }

    /// Has the card in `slot`, which `by` just discarded into a graveyard, remember it
    /// ([`Memo::DiscardedOn`]).
    ///
    /// # Errors
    ///
    /// If the memo store has no room.
    pub fn remember_discarded(
        &mut self,
        slot: L::Slot,
        by: Seat,
    ) -> Result<(), crate::fixed::Full> {
        let turn = turn_byte(self.turn.number);
        self.remember(slot, Memo::DiscardedOn { turn, by })
    }

    /// The player who discarded the card in `slot` this turn, if one did and it has stayed in
    /// the graveyard since ([`Memo::DiscardedOn`]). With no card in the game that remembers
    /// something of its turn, one AND.
    #[inline]
    pub fn discarded_this_turn_by(&self, slot: L::Slot) -> Option<Seat> {
        self.memos.find(Kinds::USED_THIS_TURN, slot, |memo| {
            if let Memo::DiscardedOn { turn, by } = memo {
                (turn == turn_byte(self.turn.number)).then_some(by)
            } else {
                None
            }
        })
    }

    /// Has the Saga in `slot`, and each card in exile exiled with it, remember that `by` put a
    /// lore counter on the Saga this turn ([`Memo::LorePutBy`]).
    ///
    /// # Errors
    ///
    /// If the memo store has no room.
    #[cold]
    #[inline(never)]
    pub fn note_lore_put(&mut self, slot: L::Slot, by: Seat) -> Result<(), Full> {
        let saga = self.object_ref(slot);
        let exiled = self.exiled_by_abilities_of(saga);
        for object in std::iter::once(slot).chain(exiled.iter()) {
            self.remember_lore_put(object, by)?;
        }
        Ok(())
    }

    /// Has each card in exile of `cards`, just exiled with `source`, remember who has put lore
    /// counters on `source` this turn: as `source` remembers it, or as it did when it left
    /// ([`crate::last_known::LastKnown`]).
    ///
    /// # Errors
    ///
    /// If the memo store has no room.
    #[cold]
    #[inline(never)]
    pub fn learn_lore_put(
        &mut self,
        cards: Bitboard<L::Slot>,
        source: ObjectRef<L>,
    ) -> Result<(), Full> {
        for by in self.players().in_seat_order() {
            let put = if self.is_current(source) {
                self.lore_put_by(source.slot, by)
            } else {
                (self.last_known(source)).is_some_and(|row| row.lore_put_by(by))
            };
            if put {
                for card in cards.iter() {
                    self.remember_lore_put(card, by)?;
                }
            }
        }
        Ok(())
    }

    fn remember_lore_put(&mut self, slot: L::Slot, by: Seat) -> Result<(), Full> {
        if self.lore_put_by(slot, by) {
            return Ok(());
        }
        self.remember(slot, Memo::LorePutBy(by))
    }

    /// Whether `by` put a lore counter this turn on the Saga in `slot`, or on the Saga the card in
    /// `slot` was exiled with ([`Memo::LorePutBy`]).
    #[inline]
    pub fn lore_put_by(&self, slot: L::Slot, by: Seat) -> bool {
        self.memos
            .has(Kinds::USED_THIS_TURN, slot, Memo::LorePutBy(by))
    }

    /// Has the permanent in `slot` remember that it became the target of a spell or ability `by`
    /// controls this turn ([`Memo::TargetedBy`]). A card in another zone remembers nothing.
    ///
    /// # Errors
    ///
    /// If the memo store has no room.
    #[cold]
    #[inline(never)]
    pub fn note_targeted(&mut self, slot: L::Slot, by: Seat) -> Result<(), Full> {
        if self.permanent_at(slot).is_none() || self.targeted_by(slot, by) {
            return Ok(());
        }
        self.remember(slot, Memo::TargetedBy(by))
    }

    /// Whether the permanent in `slot` became the target of a spell or ability `by` controlled
    /// this turn ([`Memo::TargetedBy`]).
    #[inline]
    pub fn targeted_by(&self, slot: L::Slot, by: Seat) -> bool {
        self.memos
            .has(Kinds::USED_THIS_TURN, slot, Memo::TargetedBy(by))
    }

    /// Has the card in `slot`, just put into a graveyard from the zone `from`, remember that it
    /// was this turn
    /// ([`Memo::PutIntoGraveyardThisTurn`]).
    ///
    /// # Errors
    ///
    /// If the memo store has no room.
    #[cold]
    #[inline(never)]
    pub fn remember_put_into_graveyard(&mut self, slot: L::Slot, from: Zone) -> Result<(), Full> {
        self.remember(slot, Memo::PutIntoGraveyardThisTurn(from))
    }

    /// Whether the card in `slot` was put into the graveyard it is in this turn, from the zone
    /// `from` or from anywhere, in a game with a card that asks ([`Memo::PutIntoGraveyardThisTurn`]).
    #[inline]
    pub fn put_into_graveyard_this_turn(&self, slot: L::Slot, from: Option<Zone>) -> bool {
        (self.memos)
            .find(Kinds::USED_THIS_TURN, slot, |memo| {
                if let Memo::PutIntoGraveyardThisTurn(zone) = memo {
                    Some(zone)
                } else {
                    None
                }
            })
            .is_some_and(|zone| from.is_none_or(|from| from == zone))
    }

    /// Has the card in `slot`, just put into a graveyard during combat, remember it until the
    /// combat phase ends ([`Memo::PutIntoGraveyardThisCombat`]).
    ///
    /// # Errors
    ///
    /// If the memo store has no room.
    #[cold]
    #[inline(never)]
    pub fn remember_put_into_graveyard_in_combat(&mut self, slot: L::Slot) -> Result<(), Full> {
        self.remember(slot, Memo::PutIntoGraveyardThisCombat)
    }

    /// Whether the card in `slot` was put into the graveyard it is in during the combat phase in
    /// progress, in a game with a card that asks ([`Memo::PutIntoGraveyardThisCombat`]).
    #[inline]
    pub fn put_into_graveyard_this_combat(&self, slot: L::Slot) -> bool {
        (self.memos).has(
            Kinds::USED_THIS_TURN,
            slot,
            Memo::PutIntoGraveyardThisCombat,
        )
    }

    /// Forgets which cards were put into a graveyard in the combat phase that is ending.
    #[cold]
    #[inline(never)]
    pub(crate) fn forget_combat_arrivals(&mut self) {
        let done = (self.memos).end(|e| e.memo != Memo::PutIntoGraveyardThisCombat);
        self.settle_ended(done);
    }

    /// Has the creature in `slot` remember that it was declared as a blocker this turn
    /// ([`Memo::BlockedThisTurn`]). Remembering it again, in a later combat, does nothing more.
    ///
    /// # Errors
    ///
    /// If the memo store has no room.
    #[cold]
    #[inline(never)]
    pub fn remember_blocked(&mut self, slot: L::Slot) -> Result<(), Full> {
        if self.blocked_this_turn(slot) {
            return Ok(());
        }
        self.remember(slot, Memo::BlockedThisTurn)
    }

    /// Whether the creature in `slot` was declared as a blocker this turn, in a game with a card
    /// that asks ([`Memo::BlockedThisTurn`]).
    #[inline]
    pub fn blocked_this_turn(&self, slot: L::Slot) -> bool {
        (self.memos).has(Kinds::USED_THIS_TURN, slot, Memo::BlockedThisTurn)
    }

    /// Has the permanent in `slot` remember that it came under its current controller's control
    /// this turn ([`Memo::CameUnderControlThisTurn`]). Remembering it again does nothing more.
    ///
    /// # Errors
    ///
    /// If the memo store has no room.
    #[cold]
    #[inline(never)]
    pub fn remember_came_under_control(&mut self, slot: L::Slot) -> Result<(), Full> {
        if self.came_under_control_this_turn(slot) {
            return Ok(());
        }
        // A static ability may ask which permanents these are.
        if self.layer_inputs.contains(Inputs::TURN) {
            self.flags.derived_dirty = true;
        }
        self.remember(slot, Memo::CameUnderControlThisTurn)
    }

    /// Whether the permanent in `slot` came under its current controller's control this turn
    /// ([`Memo::CameUnderControlThisTurn`]).
    #[inline]
    pub fn came_under_control_this_turn(&self, slot: L::Slot) -> bool {
        (self.memos).has(Kinds::USED_THIS_TURN, slot, Memo::CameUnderControlThisTurn)
    }

    /// Has the permanent in `slot` remember that `source` dealt damage to it this turn
    /// ([`Memo::DamagedBy`]). Remembering it twice does nothing more.
    ///
    /// # Errors
    ///
    /// If the memo store has no room.
    #[cold]
    #[inline(never)]
    pub fn remember_damaged_by(&mut self, slot: L::Slot, source: ObjectRef<L>) -> Result<(), Full> {
        let kind = crate::memos::LinkKind::Damaged;
        if self.linked(kind, source).contains(slot) {
            return Ok(());
        }
        self.remember(slot, Memo::linked(kind, source))
    }

    /// What dealt damage to the permanent in `slot` this turn ([`Memo::DamagedBy`]).
    pub fn links_to_damagers(&self, slot: L::Slot) -> impl Iterator<Item = super::Link<L>> + '_ {
        (self.memos.of(Kinds::CONVOKED).iter()).filter_map(move |e| {
            if let Memo::DamagedBy(source) = e.memo
                && e.slot == slot
            {
                Some(source)
            } else {
                None
            }
        })
    }

    /// Has the permanent in `slot` remember that it dealt combat damage to `player` this turn
    /// ([`Memo::CombatDamaged`]).
    ///
    /// # Errors
    ///
    /// If the memo store has no room.
    #[cold]
    #[inline(never)]
    pub fn remember_combat_damaged(&mut self, slot: L::Slot, player: Seat) -> Result<(), Full> {
        for e in self.memos.entries.as_mut_slice() {
            if e.slot == slot
                && let Memo::CombatDamaged(players) = &mut e.memo
            {
                players.insert(player);
                return Ok(());
            }
        }
        self.remember(slot, Memo::CombatDamaged(PlayerSet::only(player)))
    }

    /// The players to whom the permanent in `slot` dealt combat damage this turn
    /// ([`Memo::CombatDamaged`]). With no memo of the turn in the game, one AND.
    #[inline]
    pub fn combat_damaged(&self, slot: L::Slot) -> PlayerSet {
        (self.memos)
            .find(Kinds::USED_THIS_TURN, slot, |memo| {
                if let Memo::CombatDamaged(players) = memo {
                    Some(players)
                } else {
                    None
                }
            })
            .unwrap_or(PlayerSet::NOBODY)
    }

    /// Clears each object’s turn history as the next turn begins.
    pub(crate) fn forget_used_this_turn(&mut self) {
        if self.memos.kinds.0 & (Kinds::USED_THIS_TURN | Kinds::CONVOKED) != 0 {
            let done = self.memos.end(|e| {
                !matches!(
                    e.memo,
                    Memo::CastFromGraveyard(_)
                        | Memo::DamageTaken(_)
                        | Memo::Damaged
                        | Memo::NoncombatDamaged
                        | Memo::CombatDamagedCreature
                        | Memo::DamagedAnotherCreature
                        | Memo::Resolutions(..)
                        | Memo::AbilityUsedThisTurn(_)
                        | Memo::AbilityTriggered { .. }
                        | Memo::DiscardedOn { .. }
                        | Memo::LorePutBy(_)
                        | Memo::TargetedBy(_)
                        | Memo::LoyaltyExtra(_)
                        | Memo::CastThisTurn(..)
                        | Memo::FirstEntry(..)
                        | Memo::PutIntoGraveyardThisCombat
                        | Memo::BlockedThisTurn
                        | Memo::CameUnderControlThisTurn
                        | Memo::DeclaredThisCombat
                        | Memo::PutIntoGraveyardThisTurn(_)
                        | Memo::ExiledThisTurnBy(_)
                        | Memo::SurveilledBy(_)
                        | Memo::MilledThisTurn
                        | Memo::DamagedBy(_)
                        | Memo::DiedDamagedBy(_)
                        | Memo::WasBlocking(_)
                        | Memo::BlockedEarlierBy(_)
                        | Memo::InBlockThisTurnWith(_)
                        | Memo::WasBlockedBy(_)
                        | Memo::CombatDamaged(_)
                        | Memo::Attacks(..)
                        | Memo::Met(..)
                        | Memo::ModeChosenThisTurn { .. }
                )
            });
            self.settle_ended(done);
        }
    }
}

/// The low byte of a turn's number, as [`Memo::DiscardedOn`] keeps it.
const fn turn_byte(number: u16) -> u8 {
    number.to_le_bytes()[0]
}
