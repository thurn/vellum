//! The life total, creature types ([`vellum_card::ChoiceEffect::NoteUnnotedCreatureType`]) and
//! types and amounts of mana ([`vellum_card::KeywordEffect::NoteManaSpent`]) noted for a permanent.
//!
//! While the permanent exists, each type is a memo of it ([`Memo::NotedType`]). An ability of it
//! that notes a type may still be waiting or on the stack once it has left (see [CR 113.7a]):
//! "Once activated or triggered, an ability exists on the stack independently of its source." So
//! as the permanent leaves, those abilities carry the types noted so far in a group of their own
//! ([`crate::stack::TriggerInfo::carries_group`]), and one that resolves adds its type for the
//! others.
//!
//! Implements: none. Keeps the types in the memo store and with the abilities that need them.
//!
//! [CR 113.7a]: https://yawgatog.com/resources/magic-rules/#R1137a

use super::{Kinds, Layout, Memo, State};
use crate::chosen::ANOTHER;
use crate::counters::StoredKind;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Number as _, Queue as _, UnsignedNumber as _};
use crate::stack::ManaAmounts;
use crate::stack::{AbilityRef, StackItem, TriggerInfo, TriggeredAbility};
use crate::state::ObjectRef;
use crate::table::GameTable;
use vellum_card::ManaColor;

/// Keep the layout's full signed life total at byte alignment. In a small game
/// the slot and memo tag leave exactly two bytes for the value.
#[repr(Rust, packed)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct PackedLife<N: crate::LifeNumber>(pub N);

/// The notes a waiting ability will need after its source leaves (see [CR 608.2h](https://yawgatog.com/resources/magic-rules/#R6082h)):
/// "the effect uses the object's last known information."
#[derive(Clone, Copy)]
enum Notes<'a, L: Layout> {
    Types(&'a [u8]),
    Life(L::Life),
    /// The life paid as the source entered ([`Memo::EntryLifePaid`]).
    EntryLife(L::Life),
    LinkedPlayer(Seat),
    /// The card whose name was noted ([`Memo::NotedCardName`]).
    Card(L::Card),
}

/// Whether the triggered ability `of` is one of `source`'s that notes a creature type for it.
fn notes<L: Layout>(
    t: &GameTable,
    of: &AbilityRef<L, TriggeredAbility>,
    source: ObjectRef<L>,
    notes: Notes<'_, L>,
) -> bool {
    if of.source != Some(source) {
        return false;
    }
    let ability = of.ability.of_face(t.def(of.card).face(of.face));
    match notes {
        Notes::Types(_) => ability.notes_creature_type(),
        Notes::Life(_) => ability.notes_life(),
        Notes::EntryLife(_) => ability.reads_entry_life(),
        Notes::LinkedPlayer(_) => ability.links_player(),
        Notes::Card(_) => ability.reads_noted_card(),
    }
}

impl<L: Layout> Memo<L> {
    /// The amount of life it holds, noted or paid, if it holds one.
    pub(super) fn life(self) -> Option<L::Life> {
        if let Memo::NotedLife(PackedLife(life)) | Memo::EntryLifePaid(PackedLife(life)) = self {
            Some(life)
        } else {
            None
        }
    }
}

impl<L: Layout> State<L> {
    /// The life paid for the permanent in `slot` as it entered, if a replacement of its own asked for
    /// any: "the life paid as this artifact entered".
    pub fn entry_life_paid(&self, slot: L::Slot) -> Option<L::Life> {
        self.memos.find(Kinds::CHOSEN, slot, |memo| {
            if let Memo::EntryLifePaid(PackedLife(life)) = memo {
                Some(life)
            } else {
                None
            }
        })
    }

    /// Has the abilities of `source`, which is about to leave, that read the `life` paid as it
    /// entered keep that number (see CR 608.2h). An activated ability on the stack holds it as its
    /// X, since the definition check refuses such an ability with an X of its own, and a copy of the
    /// ability has it too. A triggered one carries it as it carries a noted life total. A number
    /// too large for a small game's X goes on in [`crate::Large`].
    fn keep_entry_life(
        &mut self,
        t: &GameTable,
        source: ObjectRef<L>,
        life: L::Life,
    ) -> Result<(), Full> {
        let paid = u64::try_from(life.to_i64())
            .ok()
            .and_then(L::Count::try_from_u64);
        for entry in self.stack.as_mut_slice() {
            if let StackItem::Activated { of, .. } = &entry.item
                && of.source == Some(source)
                && (TriggeredAbility::from(of.ability).of_face(t.def(of.card).face(of.face)))
                    .reads_entry_life()
            {
                debug_assert!(
                    !TriggeredAbility::from(of.ability)
                        .of_face(t.def(of.card).face(of.face))
                        .reads_activation_mana(),
                    "the mana spent takes the place of the X too"
                );
                entry.x = paid.ok_or(Full::here())?;
            }
        }
        self.carry_notes(t, source, Notes::EntryLife(life))
    }

    /// Read the most recent life total noted for this permanent, including zero or a
    /// negative total (see CR 119.1). Other permanents with the same name have their own.
    pub fn noted_life(&self, slot: L::Slot) -> Option<L::Life> {
        self.memos.find(Kinds::CHOSEN, slot, |memo| {
            if let Memo::NotedLife(PackedLife(life)) = memo {
                Some(life)
            } else {
                None
            }
        })
    }

    /// Replace this permanent's note. If it left, only its waiting triggers can read
    /// the new value (see [CR 400.7](https://yawgatog.com/resources/magic-rules/#R4007)): "An object that moves from one zone to another
    /// becomes a new object with no memory of, or relation to, its previous existence."
    ///
    /// # Errors
    ///
    /// If there is no room for the note.
    pub fn note_life(
        &mut self,
        t: &GameTable,
        source: ObjectRef<L>,
        life: L::Life,
    ) -> Result<(), Full> {
        if self.permanent(source).is_none() {
            return self.carry_notes(t, source, Notes::Life(life));
        }
        for row in self.memos.entries.as_mut_slice() {
            if row.slot == source.slot && matches!(row.memo, Memo::NotedLife(_)) {
                row.memo = Memo::NotedLife(PackedLife(life));
                return Ok(());
            }
        }
        self.remember(source.slot, Memo::NotedLife(PackedLife(life)))
    }

    /// The types of mana noted for this permanent last, a bit for each [`vellum_card::ManaColor`],
    /// and 0 with no note.
    #[cold]
    #[inline(never)]
    pub fn noted_mana(&self, slot: L::Slot) -> u8 {
        (self.memos)
            .find(Kinds::CHOSEN, slot, |memo| {
                if let Memo::NotedMana(types) = memo {
                    Some(types)
                } else {
                    None
                }
            })
            .unwrap_or(0)
    }

    /// The card whose name was noted for the permanent in `slot`, if one was.
    #[cold]
    #[inline(never)]
    pub fn noted_card(&self, slot: L::Slot) -> Option<L::Card> {
        self.memos.find(Kinds::CHOSEN, slot, |memo| {
            if let Memo::NotedCardName(card) = memo {
                Some(card)
            } else {
                None
            }
        })
    }

    /// Replaces the types of mana noted for the permanent `source` with `types`. Nothing is noted
    /// for one that has left, because only an ability of the same object reads the note (see CR
    /// 400.7), or where no mana was spent.
    ///
    /// # Errors
    ///
    /// If there is no room for the note.
    #[cold]
    #[inline(never)]
    pub fn note_mana(&mut self, source: ObjectRef<L>, types: u8) -> Result<(), Full> {
        if types == 0 || self.permanent(source).is_none() {
            return Ok(());
        }
        for row in self.memos.entries.as_mut_slice() {
            if row.slot == source.slot && matches!(row.memo, Memo::NotedMana(_)) {
                row.memo = Memo::NotedMana(types);
                return Ok(());
            }
        }
        self.remember(source.slot, Memo::NotedMana(types))
    }

    /// The counters noted for the card in `slot` as it was exiled
    /// ([`vellum_card::Bring::ExileNoting`]): each kind once, with how many.
    #[cold]
    #[inline(never)]
    pub fn noted_counters(&self, slot: L::Slot) -> Vec<(vellum_card::CounterKind, L::Count)> {
        (self.memos.entries.as_slice().iter())
            .filter_map(|e| {
                if let Memo::NotedCounters(kind, n) = e.memo
                    && e.slot == slot
                {
                    Some((kind.get(), n))
                } else {
                    None
                }
            })
            .collect()
    }

    /// Has the card in `slot`, just exiled, keep `counters`, which were on it before
    /// ([`State::noted_counters`]). A token keeps none, since it never returns (see CR 111.8).
    ///
    /// # Errors
    ///
    /// If there is no room for the note.
    #[cold]
    #[inline(never)]
    pub fn note_counters(
        &mut self,
        slot: L::Slot,
        counters: &[(vellum_card::CounterKind, L::Count)],
    ) -> Result<(), Full> {
        let object = self.object(slot);
        if object.zone() != crate::state::Zone::Exile || object.is_token() {
            return Ok(());
        }
        for &(kind, n) in counters {
            self.remember(slot, Memo::NotedCounters(StoredKind::new(kind)?, n))?;
        }
        Ok(())
    }

    /// How much mana of `color` the permanent in `slot` noted last
    /// ([`vellum_card::KeywordEffect::NoteManaAmountSpent`]).
    #[cold]
    #[inline(never)]
    pub fn noted_mana_of(&self, slot: L::Slot, color: ManaColor) -> u64 {
        (self.memos)
            .find(Kinds::CHOSEN, slot, |memo| {
                if let Memo::NotedManaOf(of, n) = memo
                    && of == color
                {
                    Some(n.to_u64())
                } else {
                    None
                }
            })
            .unwrap_or(0)
    }

    /// Replaces what the permanent `source` noted of how much mana was spent with `amounts`, by
    /// [`ManaColor`] index, which may all be 0. Nothing is noted for one that has left, because only
    /// an ability of the same object reads the note (see CR 400.7).
    ///
    /// # Errors
    ///
    /// If there is no room for the note.
    #[cold]
    #[inline(never)]
    pub fn note_mana_amounts(
        &mut self,
        source: ObjectRef<L>,
        amounts: ManaAmounts,
    ) -> Result<(), Full> {
        if self.permanent(source).is_none() {
            return Ok(());
        }
        let done = (self.memos)
            .end(|e| !(e.slot == source.slot && matches!(e.memo, Memo::NotedManaOf(..))));
        self.settle_ended(done);
        for (color, n) in ManaColor::ALL.into_iter().zip(amounts) {
            if n > 0 {
                self.remember(source.slot, Memo::NotedManaOf(color, L::Count::from(n)))?;
            }
        }
        Ok(())
    }

    /// Read the player linked to this permanent, if any.
    pub fn linked_player(&self, slot: L::Slot) -> Option<Seat> {
        self.memos.find(Kinds::CHOSEN, slot, |memo| {
            if let Memo::LinkedPlayer(player) = memo {
                Some(player)
            } else {
                None
            }
        })
    }

    /// Replace the player linked to this permanent. If it left, only its waiting triggers can
    /// read the new value (see [CR 400.7](https://yawgatog.com/resources/magic-rules/#R4007)):
    /// "An object that moves from one zone to another becomes a new object with no memory of, or
    /// relation to, its previous existence."
    ///
    /// # Errors
    ///
    /// If there is no room for the note.
    pub fn note_linked_player(
        &mut self,
        t: &GameTable,
        source: ObjectRef<L>,
        player: Seat,
    ) -> Result<(), Full> {
        if self.permanent(source).is_none() {
            return self.carry_notes(t, source, Notes::LinkedPlayer(player));
        }
        for row in self.memos.entries.as_mut_slice() {
            if row.slot == source.slot && matches!(row.memo, Memo::LinkedPlayer(_)) {
                row.memo = Memo::LinkedPlayer(player);
                return Ok(());
            }
        }
        self.remember(source.slot, Memo::LinkedPlayer(player))
    }

    /// Whether the creature type with this number ([`crate::SubtypeNumbers`]) has been noted for
    /// `source`, as its triggered ability with `info` asks when it resolves. [`ANOTHER`] stands
    /// for every type that no card of the game names. There are more of those than a permanent
    /// can note, so it is never used up.
    #[cold]
    #[inline(never)]
    pub fn has_noted_type(&self, source: ObjectRef<L>, info: TriggerInfo<L>, number: u8) -> bool {
        if number == ANOTHER {
            return false;
        }
        if self.is_current(source) {
            self.memos
                .find(Kinds::CHOSEN, source.slot, |memo| {
                    (memo == Memo::NotedType(number)).then_some(())
                })
                .is_some()
        } else {
            info.carries_group() && self.carries_creature_type(info.subject, number)
        }
    }

    /// How many creature types have been noted for the permanent in `slot`. Each one that no card
    /// of the game names ([`ANOTHER`]) counts, since there are more of those than can be noted.
    #[cold]
    #[inline(never)]
    pub fn noted_type_count(&self, slot: L::Slot) -> usize {
        (self.memos(slot).iter())
            .filter(|memo| matches!(memo, Memo::NotedType(_)))
            .count()
    }

    /// Notes the creature type with this number for `source`. If it has left, its other
    /// abilities that are still to note a type carry this one, unless no card of the game names
    /// it, since that one can be noted again ([`State::has_noted_type`]).
    ///
    /// # Errors
    ///
    /// If the memo store, or the store of what abilities carry, has no room.
    #[cold]
    #[inline(never)]
    pub fn note_creature_type(
        &mut self,
        t: &GameTable,
        source: ObjectRef<L>,
        number: u8,
    ) -> Result<(), Full> {
        if self.is_current(source) {
            return self.remember(source.slot, Memo::NotedType(number));
        }
        if number == ANOTHER {
            return Ok(());
        }
        self.carry_notes(t, source, Notes::Types(&[number]))
    }

    /// Has the waiting abilities of the permanent in `slot`, which is about to leave, carry the
    /// life total and creature types noted for it.
    #[cold]
    #[inline(never)]
    pub(crate) fn keep_notes(&mut self, t: &GameTable, slot: L::Slot) -> Result<(), Full> {
        let mut noted: Vec<u8> = Vec::new();
        for memo in self.memos(slot).iter() {
            if let Memo::NotedType(number) = memo
                && number != ANOTHER
            {
                noted.push(number);
            }
        }
        let source = self.object_ref(slot);
        if let Some(life) = self.noted_life(slot) {
            self.carry_notes(t, source, Notes::Life(life))?;
        }
        if let Some(life) = self.entry_life_paid(slot) {
            self.keep_entry_life(t, source, life)?;
        }
        if let Some(player) = self.linked_player(slot) {
            self.carry_notes(t, source, Notes::LinkedPlayer(player))?;
        }
        if let Some(card) = self.noted_card(slot) {
            self.carry_notes(t, source, Notes::Card(card))?;
        }
        if !noted.is_empty() {
            self.carry_notes(t, source, Notes::Types(&noted))?;
        }
        Ok(())
    }

    /// Give every waiting ability that needs these notes the same group. With no such
    /// ability, nothing is kept.
    fn carry_notes(
        &mut self,
        t: &GameTable,
        source: ObjectRef<L>,
        values: Notes<'_, L>,
    ) -> Result<(), Full> {
        let mut asks = false;
        let mut group = None;
        let waiting = (self.triggers.as_slice().iter().map(|tr| (&tr.of, &tr.info))).chain(
            (self.stack.as_slice().iter()).filter_map(|entry| match &entry.item {
                StackItem::Triggered { of, info } => Some((of, info)),
                StackItem::Spell { .. } | StackItem::Activated { .. } => None,
            }),
        );
        for (of, info) in waiting {
            if notes(t, of, source, values) {
                asks = true;
                group = group.or(info.carries_group().then_some(info.subject));
            }
        }
        if !asks {
            return Ok(());
        }
        let group = match group {
            Some(group) => group,
            None => self.free_group()?,
        };
        match values {
            Notes::Life(life) | Notes::EntryLife(life) => self.carry_life(group, life)?,
            Notes::LinkedPlayer(player) => self.carry_linked_player(group, player)?,
            Notes::Card(card) => self.carry_printed_card(group, card)?,
            Notes::Types(numbers) => {
                for &number in numbers {
                    self.carry_creature_type(group, number)?;
                }
            }
        }
        for tr in self.triggers.as_mut_slice() {
            if notes(t, &tr.of, source, values) {
                tr.info.subject = group;
            }
        }
        for entry in self.stack.as_mut_slice() {
            if let StackItem::Triggered { of, info } = &mut entry.item
                && notes(t, of, source, values)
            {
                info.subject = group;
            }
        }
        Ok(())
    }
}
