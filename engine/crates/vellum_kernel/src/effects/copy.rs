//! Copy effects: the entries of the Effects store that give an object the copiable values of
//! another, with the exceptions they were made with ([`Continuous::Copy`]).
//!
//! A copy takes what it copies (see [CR 707.2]): "When copying an object, the copy acquires the
//! copiable values of the original object's characteristics". The object's definition and face hold the values it copied, so
//! [`State::copiable`] reads what it reads of any object, and [`Flag::Copy`] says an entry
//! holds the rest: the exceptions (see [CR 707.9b]): "The final set of values for that
//! characteristic becomes part of the copiable values of the copy."
//!
//! A token's copy effect makes it a copy of what it copied for as long as it exists
//! (see [CR 111.3]): "The characteristic values defined this way are functionally equivalent to
//! the characteristic values that are printed on a card; for example, they define the token's
//! copiable values." The zone move carries it to the token's next incarnation. A card under a
//! copy effect, such as one that entered as a copy, remembers the card it really is
//! ([`Memo::Really`]), and is that card again as the zone move ends the effect with the rest
//! of what the stores hold about it.
//!
//! [CR 707.2]: https://yawgatog.com/resources/magic-rules/#R7072
//! [CR 707.9b]: https://yawgatog.com/resources/magic-rules/#R7079b
//! [CR 111.3]: https://yawgatog.com/resources/magic-rules/#R1113
//!
//! Implements: none. Stores and applies effects with copiable values supplied by the caller.

use vellum_card::FaceIx;
use vellum_card::definition::Shape;

use super::{Affects, Continuous, ContinuousEffect, Effects, Kinds, Payload};
use crate::bitboard::Bitboard;
use crate::fixed::Full;
use crate::ids::SlotId;
use crate::invariants::{At, Violation, check};
use crate::layout::{Layout, Queue};
use crate::memos::Memo;
use crate::object::{Flag, ObjectRef};
use crate::query::Copiable;
use crate::reference::Permanent;
use crate::state::State;
use crate::store::Duration;
use crate::table::GameTable;

/// A copy effect as the zone move carries it to an object's next incarnation: all of its
/// entry but the object it affects.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Carried<L: Layout> {
    source: L::Card,
    timestamp: u16,
    duration: Duration,
    values: Copiable<L>,
}

impl<L: Layout> Effects<L> {
    /// The latest copy effect on the object in `slot`, of those still on it: the one layer 1
    /// applies last, and so the one whose values it has (see [CR 613.7]): "An effect with an
    /// earlier timestamp is applied before an effect with a later timestamp."
    ///
    /// [CR 613.7]: https://yawgatog.com/resources/magic-rules/#R6137
    pub(crate) fn latest_copy(&self, slot: L::Slot) -> Option<&ContinuousEffect<L>> {
        self.latest_copy_of(slot, &|_| true)
    }

    /// The latest copy effect on the object in `slot` of those whose duration `lasts` accepts.
    pub(crate) fn latest_copy_of(
        &self,
        slot: L::Slot,
        lasts: &dyn Fn(Duration) -> bool,
    ) -> Option<&ContinuousEffect<L>> {
        self.of(Kinds::COPY)
            .iter()
            .filter(|e| {
                matches!(e.payload, Payload::Copy(_))
                    && matches!(e.affected, Affects::Object { slot: s, .. } if s == slot)
                    && lasts(e.duration)
            })
            // The text a graveyard's top card gives applies in layer 3, after every copy effect.
            .max_by_key(|e| (e.duration == Duration::WhileFullText, e.timestamp))
    }

    /// Has each copy effect on the permanent in `slot` that gives it the values of a Room give
    /// them with the face `up`: the doors are the permanent's own, whatever it copies (see
    /// CR 709.5b).
    #[cold]
    #[inline(never)]
    pub(crate) fn turn_copied_rooms(&mut self, t: &GameTable, slot: L::Slot, up: FaceIx) {
        for e in self.entries.as_mut_slice() {
            if matches!(e.affected, Affects::Object { slot: s, .. } if s == slot)
                && let Payload::Copy(values) = &mut e.payload
                && values.shape(t) == Shape::Room
            {
                *values = (*values).turned(t, up);
            }
        }
    }
}

impl<L: Layout> State<L> {
    /// The copiable values the latest copy effect on the object in `slot` gives it. Asked
    /// only of an object with [`Flag::Copy`], which has one.
    #[cold]
    #[inline(never)]
    pub(crate) fn copy_effect(&self, slot: L::Slot) -> Copiable<L> {
        if let Some(Payload::Copy(values)) = self.effects.latest_copy(slot).map(|e| e.payload) {
            values
        } else {
            debug_assert!(false, "a copy with no copy effect");
            Copiable::default()
        }
    }

    /// The objects under a copy effect that a spell or ability of the game-table card `source`
    /// created.
    #[cold]
    #[inline(never)]
    pub(crate) fn copies_by(&self, source: L::Card) -> Vec<L::Slot> {
        self.effects
            .of(Kinds::COPY)
            .iter()
            .filter(|e| e.source == source)
            .filter_map(|e| match (e.affected, e.payload) {
                (Affects::Object { slot, .. }, Payload::Copy(_)) => Some(slot),
                _ => None,
            })
            .collect()
    }

    /// The copy effect a token keeps as it changes zones, or a card as the spell it is becomes a
    /// permanent, read before the move ends what the
    /// stores hold about it: a token copy is a copy wherever it is until it ceases to exist
    /// (see [CR 111.3]), which is what its values were defined as. The static ability of an
    /// attachment ([`Duration::WhileStaticApplies`]) made none of its values, and stays behind, as
    /// does the text of a graveyard's top card ([`Duration::WhileFullText`]).
    ///
    /// [CR 111.3]: https://yawgatog.com/resources/magic-rules/#R1113
    #[cold]
    #[inline(never)]
    pub(crate) fn carried_copy(&self, slot: L::Slot) -> Option<Carried<L>> {
        let e = (self.effects).latest_copy_of(slot, &|duration| {
            !matches!(
                duration,
                Duration::WhileStaticApplies | Duration::WhileFullText
            )
        })?;
        let Payload::Copy(values) = e.payload else {
            return None;
        };
        Some(Carried {
            source: e.source,
            timestamp: e.timestamp,
            duration: e.duration,
            values,
        })
    }

    /// What the zone move keeps of the copy effect on the object in `slot` as it leaves: a
    /// token's effect to carry to its next incarnation ([`State::carried_copy`]). A card under
    /// the effect is made the card it really is again ([`Memo::Really`]) and keeps nothing, unless it
    /// is a spell that becomes a permanent, `to` the battlefield, which stays a copy (see [CR
    /// 400.7a]): "Effects from spells, activated abilities, and triggered abilities that change the
    /// characteristics or controller of a permanent spell on the stack continue to apply to the
    /// permanent that spell becomes." The
    /// move then ends the effect and the memo with the rest of what the stores hold. Neither
    /// is read by the move before then. Out of line, so a move of an object that is no copy
    /// pays only the test of its flag.
    ///
    /// [CR 400.7a]: https://yawgatog.com/resources/magic-rules/#R4007a
    #[cold]
    #[inline(never)]
    pub(crate) fn leaving_copy(
        &mut self,
        slot: L::Slot,
        to: vellum_card::Zone,
    ) -> Option<Carried<L>> {
        if self.object(slot).is_token() {
            let carried = self.carried_copy(slot);
            // A token that only an attachment made a copy is what it was made as again.
            let card = match carried {
                Some(carried) => Some(carried.values.card()),
                None => self.really(slot),
            };
            let o = self.object_mut(slot);
            o.card = card.unwrap_or(o.card);
            o.flags.set(Flag::Copy, false);
            return carried;
        }
        let carried = if self.object(slot).zone == vellum_card::Zone::Stack
            && to == vellum_card::Zone::Battlefield
        {
            self.carried_copy(slot)
        } else {
            None
        };
        let card = self.really_is(slot);
        let o = self.object_mut(slot);
        o.card = card;
        o.flags.set(Flag::Copy, false);
        carried
    }

    /// Makes the card that is `spell` the card it really is again, before an effect moves it to the
    /// battlefield without its resolving ([`State::leaving_copy`]). A copy of a spell stays what it is.
    #[cold]
    #[inline(never)]
    pub fn end_card_copy(&mut self, spell: crate::reference::Spell<L>) {
        let o = self.object(spell.slot());
        if o.flags.has(Flag::Copy) && !o.is_token() {
            self.leaving_copy(spell.slot(), vellum_card::Zone::Nowhere);
        }
    }

    /// Puts a carried copy effect back on the object now in `slot`, with the timestamp it
    /// began with.
    #[cold]
    #[inline(never)]
    pub(crate) fn carry_copy(&mut self, slot: L::Slot, carried: Carried<L>) -> Result<(), Full> {
        let object = self.object_ref(slot);
        let effect = Continuous::Copy(object, carried.values);
        self.push_effect(carried.source, effect, carried.duration, carried.timestamp)
    }

    /// Makes the object `object` take the values a copy effect starting on it gives it: its
    /// definition becomes the one it copied, and [`Flag::Copy`] says the entry holds its
    /// exceptions. A card first remembers the card it really is ([`Memo::Really`]). Its face
    /// is set as it enters, and turns as its own does. [`Full`] if the memo had no room.
    pub(super) fn take_copied_values(
        &mut self,
        object: ObjectRef<L>,
        values: Copiable<L>,
    ) -> Result<(), Full> {
        let o = self.object(object.slot).clone();
        if !o.is_token() && !o.flags.has(Flag::Copy) {
            self.remember(object.slot, Memo::Really(o.card))?;
        }
        let o = self.object_mut(object.slot);
        o.card = values.card();
        o.flags.set(Flag::Copy, true);
        self.flags.derived_dirty = true;
        Ok(())
    }

    /// The copy effect that the token in `slot` was made with, if it is a token copy with exceptions
    /// that has stayed what it was made as (see CR 111.3). It is part of what the token is, so
    /// another copy effect applies over it. A token has no other copy effect without a
    /// duration unless it remembers its own card ([`Memo::Really`]).
    fn made_as_copy(&self, slot: L::Slot) -> Option<&ContinuousEffect<L>> {
        let o = self.object(slot);
        if !o.is_token() || !o.flags.has(Flag::Copy) || self.really(slot).is_some() {
            return None;
        }
        (self.effects).latest_copy_of(slot, &|duration| duration == Duration::Indefinite)
    }

    /// Whether another copy effect applies over `made`, the one the token in `slot` was made with.
    fn covers(&self, slot: L::Slot, made: &ContinuousEffect<L>) -> bool {
        (self.effects.latest_copy(slot)).is_some_and(|e| e.duration != made.duration)
    }

    /// The card or token that represents the object in `slot`, whatever it is a copy of: a copy
    /// effect changes an object's characteristics, not the card it is (see CR 707.2). For a
    /// card it is [`State::card_really_is`].
    #[cold]
    #[inline(never)]
    pub fn own_card(&self, slot: L::Slot) -> L::Card {
        if let Some(Payload::Copy(values)) = self.made_as_copy(slot).map(|e| e.payload) {
            return values.card();
        }
        self.really(slot).unwrap_or(self.object(slot).card)
    }

    /// The face that the card or token in `slot` has up itself: under a copy effect, not the
    /// face it shows (see CR 701.27d).
    #[cold]
    #[inline(never)]
    pub fn own_face(&self, slot: L::Slot) -> FaceIx {
        let shown = self.object(slot).face;
        match self.made_as_copy(slot) {
            Some(made) if !self.covers(slot, made) => return shown,
            _ => {}
        }
        self.side_under_copy(slot).unwrap_or(shown)
    }

    /// The face that a double-faced permanent has up under a copy effect that shows another, if
    /// one does.
    #[cold]
    #[inline(never)]
    pub fn side_under_copy(&self, slot: L::Slot) -> Option<FaceIx> {
        if let Some(face) = self.face_under_copy(slot) {
            return Some(face);
        }
        let made = (self.made_as_copy(slot)).filter(|made| self.covers(slot, made))?;
        if let Payload::Copy(values) = made.payload {
            Some(values.face_up())
        } else {
            None
        }
    }

    /// Turns the card or token in `slot`, which is a copy, to its face `to`. Whether what it copies
    /// still shows, so that the face it shows stays (see CR 701.27d).
    #[cold]
    #[inline(never)]
    pub(crate) fn turn_under_copy(&mut self, t: &GameTable, slot: L::Slot, to: FaceIx) -> bool {
        let remembered = self.memos.turn_under_copy(slot, to);
        let Some(made) = self.made_as_copy(slot) else {
            return remembered;
        };
        let covered = self.covers(slot, made);
        for e in self.effects.entries.as_mut_slice() {
            if e.duration == Duration::Indefinite
                && matches!(e.affected, Affects::Object { slot: s, .. } if s == slot)
                && let Payload::Copy(values) = &mut e.payload
            {
                *values = (*values).turned(t, to);
            }
        }
        covered
    }

    /// Has the token in `slot` remember the card it is ([`Memo::Really`]) before a copy effect
    /// lasting for `duration` starts on it. One made as a copy with exceptions keeps the effect it
    /// was made with under a shorter one, which says what it is, and loses it to one with no
    /// duration. A card remembers its own as the effect starts ([`State::take_copied_values`]).
    pub(crate) fn keep_token(&mut self, slot: L::Slot, duration: Duration) -> Result<(), Full> {
        let o = self.object(slot);
        let forgets = !o.flags.has(Flag::Copy)
            || (duration == Duration::Indefinite && self.made_as_copy(slot).is_some());
        if o.is_token() && forgets {
            self.remember(slot, Memo::Really(self.own_card(slot)))?;
        }
        Ok(())
    }

    /// Has the permanent in `slot` remember what it is itself before a copy effect lasting for
    /// `duration` starts on it: a token its card ([`State::keep_token`]), and a double-faced
    /// permanent the face it has up ([`Memo::FaceUnderCopy`]). It can still turn over while a copy
    /// effect supplies its characteristics (see [CR 701.27c]): "Any effects that applied to that
    /// permanent will continue to apply to it." One that is face down has its front face up once
    /// it is turned face up (see CR 712.12a).
    ///
    /// [CR 701.27c]: https://yawgatog.com/resources/magic-rules/#R70127c
    pub(super) fn keep_side(
        &mut self,
        t: &GameTable,
        slot: L::Slot,
        duration: Duration,
    ) -> Result<(), Full> {
        let forgets = !self.object(slot).flags.has(Flag::Copy)
            || (duration == Duration::Indefinite && self.made_as_copy(slot).is_some());
        if forgets && self.is_double_faced(t, slot) && self.face_under_copy(slot).is_none() {
            let up = self.own_face(slot);
            let up = if up.is_face_down() { FaceIx::FRONT } else { up };
            self.remember(slot, Memo::FaceUnderCopy(up))?;
        }
        self.keep_token(slot, duration)
    }

    /// Makes `permanent` become a copy with the copiable values `values`, by an
    /// effect of the card `source` lasting for `duration` (see [CR 707.2]): "When copying an
    /// object, the copy acquires the copiable values of the original object's characteristics".
    /// It is not entering: its counters, status and memos stay. Flip characteristics use the
    /// copy's own flipped status. When `duration` ends, [`State::restore_faces`] restores the
    /// permanent to its latest remaining copy effect, or to its original definition
    /// ([`Memo::Really`]) if none remains.
    ///
    /// When `duration` is [`Duration::Indefinite`], any copy effect already on the permanent is
    /// ended first: it cannot outlast the new effect, and the new effect, applied after it in
    /// layer 1, replaces every value it gives (see [CR 613.2a]): "Layer 1a: Copiable effects are
    /// applied." A copy effect with a shorter duration keeps earlier copy effects on the
    /// permanent so they show again once it ends. [`Full`] if the stores had no room.
    ///
    /// [CR 707.2]: https://yawgatog.com/resources/magic-rules/#R7072
    /// [CR 613.2a]: https://yawgatog.com/resources/magic-rules/#R6132a
    #[cold]
    #[inline(never)]
    pub fn become_copy(
        &mut self,
        t: &GameTable,
        source: L::Card,
        permanent: Permanent<L>,
        values: Copiable<L>,
        duration: Duration,
    ) -> Result<(), Full> {
        let slot = permanent.slot();
        self.end_full_text(slot);
        let flipped = self.object(slot).flags.has(Flag::Flipped);
        self.keep_side(t, slot, duration)?;
        self.shelve_choices(slot, values.card())?;
        let values = self.with_own_doors(t, slot, values.with_flipped_status(t, flipped))?;
        self.set_copy(source, permanent, values, duration)
    }

    /// [`State::become_copy`] with a duration bound to `holder` (see CR 611.2b): starts the
    /// copy effect and records a [`Memo::Holds`] memo on `holder`.
    #[cold]
    #[inline(never)]
    pub fn become_copy_bound(
        &mut self,
        t: &GameTable,
        holder: Permanent<L>,
        source: L::Card,
        permanent: Permanent<L>,
        values: Copiable<L>,
        duration: Duration,
    ) -> Result<(), Full> {
        debug_assert!(duration.bound_to_source());
        let slot = permanent.slot();
        self.end_full_text(slot);
        let flipped = self.object(slot).flags.has(Flag::Flipped);
        self.keep_side(t, slot, duration)?;
        let values = self.with_own_doors(t, slot, values.with_flipped_status(t, flipped))?;
        self.show_copied_face(slot, values.face_up());
        self.flags.derived_dirty = true;
        let copy = Continuous::Copy(permanent.into(), values);
        self.start_bound(holder, source, copy, duration)
    }

    /// Records the copy after the caller determines which face its values come from, and has the
    /// permanent remember what it is itself ([`State::keep_side`]).
    pub(crate) fn set_copy(
        &mut self,
        source: L::Card,
        permanent: Permanent<L>,
        values: Copiable<L>,
        duration: Duration,
    ) -> Result<(), Full> {
        let slot = permanent.slot();
        if duration == Duration::Indefinite {
            let ended = self.effects.end(|e| {
                !(matches!(e.payload, Payload::Copy(_) | Payload::CopiedInherited(..))
                    && matches!(e.affected, Affects::Object { slot: s, .. } if s == slot))
            });
            debug_assert_eq!(ended.any, self.object(slot).flags.has(Flag::Copy));
        }
        self.show_copied_face(slot, values.face_up());
        self.flags.derived_dirty = true;
        let copy = Continuous::Copy(permanent.into(), values);
        self.start_effect(source, copy, duration)
    }

    /// Restores the card and face of each object marked as a copy whose copy effect ended:
    /// to its latest remaining copy effect (see [CR 613.1a]: "Layer 1: Rules and effects that
    /// modify copiable values are applied.", and see [CR 613.7]), or to the card it really is
    /// ([`Memo::Really`]) with [`Flag::Copy`] cleared and [`Memo::Really`] dropped when no
    /// copy effect remains. Counters, damage, tapped state and non-copy effects stay
    /// (see [CR 707.2]: "Other effects ..., status, counters, and stickers are not copied.").
    /// Out of line: called only when a copy effect ends.
    ///
    /// [CR 613.1a]: https://yawgatog.com/resources/magic-rules/#R6131a
    /// [CR 613.7]: https://yawgatog.com/resources/magic-rules/#R6137
    /// [CR 707.2]: https://yawgatog.com/resources/magic-rules/#R7072
    #[cold]
    #[inline(never)]
    pub(crate) fn restore_faces(&mut self) {
        let mut cleared = Bitboard::<L::Slot>::EMPTY;
        for slot in L::Slot::all() {
            if !self.object(slot).flags.has(Flag::Copy) {
                continue;
            }
            if let Some(Payload::Copy(values)) = self.effects.latest_copy(slot).map(|e| e.payload) {
                self.object_mut(slot).card = values.card();
                self.show_copied_face(slot, values.face_up());
                self.unshelve_choices(slot);
            } else {
                let card = self.really(slot).unwrap_or_else(|| {
                    debug_assert!(
                        false,
                        "a permanent whose copy effect ended with no memo of what it is"
                    );
                    self.object(slot).card
                });
                // A Room has the doors it unlocked itself (see CR 709.5b).
                let face = self
                    .doors_under(slot)
                    .or_else(|| self.face_under_copy(slot))
                    .unwrap_or(FaceIx::FRONT);
                self.object_mut(slot).card = card;
                self.show_copied_face(slot, face);
                self.object_mut(slot).flags.set(Flag::Copy, false);
                self.unshelve_choices(slot);
                cleared.insert(slot);
            }
        }
        if !cleared.is_empty() {
            let _ = self.memos.end(|e| {
                !(cleared.contains(e.slot)
                    && matches!(
                        e.memo,
                        Memo::Really(_) | Memo::Doors(_) | Memo::FaceUnderCopy(_)
                    ))
            });
        }
    }

    /// Puts the face `up` of the values that now apply to the object in `slot` up, unless it
    /// is face down. A face-down permanent that becomes a copy stays face down, since the
    /// face-down status applies after copy effects (see [CR 613.2b]): "Layer 1b: Face-down
    /// spells and permanents have their characteristics modified as defined in rule 708.2."
    ///
    /// [CR 613.2b]: https://yawgatog.com/resources/magic-rules/#R6132b
    fn show_copied_face(&mut self, slot: L::Slot, up: FaceIx) {
        let o = self.object_mut(slot);
        if !o.face.is_face_down() {
            o.face = up;
        }
    }

    /// Whether a copy effect on the object in `slot` lasts until it is turned face down
    /// ([`Duration::UntilTurnedFaceDown`]).
    #[must_use]
    pub fn copies_until_turned_face_down(&self, slot: L::Slot) -> bool {
        (self.effects.latest_copy(slot))
            .is_some_and(|e| e.duration == Duration::UntilTurnedFaceDown)
    }

    /// The face a copy effect on the object in `slot` puts up as it is turned face up, if one
    /// applies to it: the copied one, which may not be a front face.
    #[cold]
    #[inline(never)]
    pub(crate) fn copied_face(&self, slot: L::Slot) -> Option<FaceIx> {
        if let Payload::Copy(values) = self.effects.latest_copy(slot)?.payload {
            Some(values.face_up()).filter(|face| !face.is_face_down())
        } else {
            None
        }
    }

    /// Records the X and creator that a temporary copy effect at `timestamp` gave the affected
    /// object, with the same `source`, `affected`, `duration` and `timestamp` as the
    /// [`Payload::Copy`] entry so that ending the copy effect ends this entry with it.
    ///
    /// # Errors
    ///
    /// If the continuous effects store has no room.
    #[cold]
    #[inline(never)]
    pub(crate) fn push_copied_inherited(
        &mut self,
        source: L::Card,
        affected: Affects<L>,
        duration: Duration,
        timestamp: u16,
        x: L::Count,
        creator: Option<crate::memos::Link<L>>,
    ) -> Result<(), Full> {
        let payload = Payload::CopiedInherited(x, creator);
        self.effects.entries.push(ContinuousEffect {
            source,
            timestamp,
            duration,
            affected,
            payload,
        })?;
        self.effects.kinds.0 |= payload.kind();
        if let Some(object) = affected.as_object() {
            debug_assert!(self.is_current(object));
            self.keyed.insert(object.slot);
        }
        self.flags.derived_dirty = true;
        Ok(())
    }

    /// The X and creator brought by the latest temporary copy effect on the object in `slot`, if
    /// one is active. With no temporary copy inheriting an X or creator in the game, one AND.
    #[inline]
    pub(crate) fn copied_inherited(
        &self,
        slot: L::Slot,
    ) -> Option<(L::Count, Option<crate::memos::Link<L>>)> {
        if self.effects.of(Kinds::COPIED_INHERITED).is_empty() {
            return None;
        }
        self.copied_inherited_now(slot)
    }

    #[cold]
    #[inline(never)]
    fn copied_inherited_now(
        &self,
        slot: L::Slot,
    ) -> Option<(L::Count, Option<crate::memos::Link<L>>)> {
        let latest = self
            .effects
            .latest_copy_of(slot, &|d| d != Duration::WhileFullText)?;
        self.effects
            .of(Kinds::COPIED_INHERITED)
            .iter()
            .find_map(|e| match (e.affected, e.payload) {
                (Affects::Object { slot: s, .. }, Payload::CopiedInherited(x, creator))
                    if s == slot && e.timestamp == latest.timestamp =>
                {
                    Some((x, creator))
                }
                _ => None,
            })
    }

    /// The card a card under a copy effect really is, which the zone move makes it again as
    /// the effect ends ([`Memo::Really`]): read before the move ends the memo.
    #[cold]
    #[inline(never)]
    pub(crate) fn really_is(&self, slot: L::Slot) -> L::Card {
        debug_assert!(!self.object(slot).is_token());
        self.really(slot).unwrap_or_else(|| {
            debug_assert!(
                false,
                "a card under a copy effect with no memo of what it is"
            );
            self.object(slot).card
        })
    }
}

/// The invariant of the copy effects: an object has [`Flag::Copy`] exactly when a copy effect
/// is on it, and its definition is the one its latest copy effect gives it.
pub(super) fn check_copies<L: Layout>(effects: &Effects<L>, s: &State<L>) -> Result<(), Violation> {
    for e in effects.of(Kinds::COPY) {
        if let (Affects::Object { slot, .. }, Payload::Copy(_)) = (e.affected, e.payload) {
            check(
                s.object(slot).flags().has(Flag::Copy),
                "a copy effect on an object not marked a copy",
                Some(At::Slot(slot.index())),
            )?;
        }
    }
    for slot in L::Slot::all() {
        let o = s.object(slot);
        if !o.flags().has(Flag::Copy) {
            continue;
        }
        let at = Some(At::Slot(slot.index()));
        let latest = effects.latest_copy(slot);
        check(latest.is_some(), "a copy with no copy effect", at)?;
        check(
            o.is_token() || s.really(slot).is_some(),
            "a card under a copy effect does not remember the card it is",
            at,
        )?;
        if let Some(Payload::Copy(values)) = latest.map(|e| e.payload) {
            check(
                values.card() == o.card,
                "a copy's definition is not the one its copy effect gives it",
                at,
            )?;
        }
    }
    for e in effects.of(Kinds::COPIED_INHERITED) {
        if let (Affects::Object { slot, .. }, Payload::CopiedInherited(..)) =
            (e.affected, e.payload)
        {
            let matched = effects.of(Kinds::COPY).iter().any(|c| {
                matches!(c.payload, Payload::Copy(_))
                    && c.affected == e.affected
                    && c.timestamp == e.timestamp
                    && c.duration == e.duration
            });
            check(
                matched,
                "copied inherited values without a matching copy effect",
                Some(At::Slot(slot.index())),
            )?;
        }
    }
    Ok(())
}
