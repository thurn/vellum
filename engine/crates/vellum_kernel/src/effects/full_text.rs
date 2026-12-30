//! "As long as the top card of your graveyard is a creature card, this creature has the full text of
//! that card": the text a permanent has from that card
//! ([`vellum_card::Modification::FullTextOfGraveyardTop`]).
//!
//! It is an entry of the Effects store that holds the printed values of the card, kept as a copy
//! effect is ([`super::copy`]), so that everything which asks what a permanent is, or which
//! abilities it has, finds them. Two things set it apart from a copy effect:
//!
//! - It applies in layer 3 (see [CR 613.1c]), so it comes after every copy effect, whatever their
//!   timestamps are.
//! - Its values are not copiable (see [CR 707.2]): "Other effects (including type-changing and
//!   text-changing effects), status, counters, and stickers are not copied." Whatever copies the
//!   permanent reads [`State::copiable_to_copy`].
//!
//! It lasts for [`Duration::WhileFullText`]: [`State::settle_full_texts`] ends the entries the rules
//! no longer want and starts those that are missing. The permanent never leaves the battlefield, so
//! its counters, damage, attachments and status stay, and it doesn't enter.
//!
//! Implements: none. Stores the texts for the rules that say when they apply.
//!
//! [CR 613.1c]: https://yawgatog.com/resources/magic-rules/#R6131c
//! [CR 707.2]: https://yawgatog.com/resources/magic-rules/#R7072

use vellum_card::{FaceIx, Modification};

use super::{Affects, Continuous, ContinuousEffect, Kinds, Payload};
use crate::copiable::additions::Addition;
use crate::fixed::Full;
use crate::layout::Layout;
use crate::memos::Memo;
use crate::object::Flag;
use crate::query::Copiable;
use crate::reference::Permanent;
use crate::state::State;
use crate::store::Duration;
use crate::table::{Capability, GameTable};

/// The text a permanent has now from the top card of a graveyard.
#[derive(Clone, Copy, Debug)]
pub struct FullText<L: Layout> {
    /// The permanent.
    pub on: Permanent<L>,
    /// What is printed on the card, with the ability that the permanent has beside it.
    pub text: Copiable<L>,
}

impl<L: Layout> FullText<L> {
    /// Whether `e` gives this text. Which face of it is up is the permanent's own.
    fn is(&self, e: &ContinuousEffect<L>) -> bool {
        e.affected == Affects::object(self.on.into())
            && matches!(e.payload, Payload::Copy(text)
                if text.card() == self.text.card() && text.additions().eq(self.text.additions()))
    }
}

/// Whether `e` is an effect that [`State::settle_full_texts`] started.
fn settled<L: Layout>(e: &ContinuousEffect<L>) -> bool {
    e.duration == Duration::WhileFullText
}

impl<L: Layout> Copiable<L> {
    /// What these values, those of a permanent that has left, were without the text of a
    /// graveyard's top card, for a copy of it (see [CR 707.2]). The ability that the text came with
    /// says which card had the static ability that gave it. The exceptions of a copy effect that made
    /// the permanent such a card are not known any more.
    ///
    /// [CR 707.2]: https://yawgatog.com/resources/magic-rules/#R7072
    #[must_use]
    pub fn without_full_text(self, t: &GameTable) -> Copiable<L> {
        if !self.is_excepted() || !t.can(Capability::TakesFullText) {
            return self;
        }
        (self
            .additions()
            .find(|&addition| comes_with_full_text(addition, t)))
        .map_or(self, |addition| {
            Copiable::of_face(addition.card(), addition.face())
        })
    }
}

/// Whether `addition` is what [`Modification::FullTextOfGraveyardTop`] adds to a card's text.
#[allow(
    clippy::disallowed_methods,
    reason = "reads the printed face that lists the exception"
)]
fn comes_with_full_text<C: crate::ids::CardId>(addition: Addition<C>, t: &GameTable) -> bool {
    let Some(except) = addition.except() else {
        return false;
    };
    let face = t.def(addition.card()).face(addition.face());
    (face
        .abilities
        .iter()
        .filter_map(vellum_card::Ability::layer))
    .any(|spec| {
        matches!(spec.modifications,
            [Modification::FullTextOfGraveyardTop { with, .. }] if *with == except)
    })
}

impl<L: Layout> State<L> {
    /// Whether the permanent in `slot` has the text of a graveyard's top card now. With no copy
    /// effect or such text in the game, one AND.
    #[inline]
    pub fn has_full_text(&self, slot: L::Slot) -> bool {
        !self.effects.of(Kinds::COPY).is_empty()
            && self.object(slot).flags.has(Flag::Copy)
            && self.effects.latest_copy(slot).is_some_and(settled)
    }

    /// The copiable values of the object in `slot` for something that copies it: [`State::copiable`],
    /// but for a permanent with the text of a graveyard's top card those it has beneath that text
    /// (see [CR 707.2]).
    ///
    /// [CR 707.2]: https://yawgatog.com/resources/magic-rules/#R7072
    #[inline]
    pub fn copiable_to_copy(&self, slot: L::Slot) -> Copiable<L> {
        if self.has_full_text(slot) && !self.object(slot).face.is_face_down() {
            self.copiable_beneath(slot)
        } else {
            self.copiable(slot)
        }
    }

    #[cold]
    #[inline(never)]
    fn copiable_beneath(&self, slot: L::Slot) -> Copiable<L> {
        let copied = (self.effects)
            .latest_copy_of(slot, &|duration| duration != Duration::WhileFullText)
            .map(|e| e.payload);
        if let Some(Payload::Copy(values)) = copied {
            return values;
        }
        let card = self.really(slot).unwrap_or(self.object(slot).card);
        let face = (self.doors_under(slot))
            .or_else(|| self.face_under_copy(slot))
            .unwrap_or(FaceIx::FRONT);
        Copiable::of_face(card, face)
    }

    /// The values whose abilities the permanent in `slot` has before the text of a graveyard's top
    /// card takes their place: the text it took in an exchange, or else its copiable values.
    #[cold]
    #[inline(never)]
    pub fn text_beneath(&self, slot: L::Slot) -> Copiable<L> {
        (self.latest_rules_text(slot)).map_or_else(|| self.copiable_to_copy(slot), |(_, text)| text)
    }

    /// Ends the text that the permanent in `slot` has from a graveyard's top card, if it has one.
    /// The next recompute of the layers gives it back if the permanent still says so.
    pub(crate) fn end_full_text(&mut self, slot: L::Slot) {
        if self.has_full_text(slot) {
            let on = |e: &ContinuousEffect<L>| matches!(e.affected, Affects::Object { slot: on, .. } if on == slot);
            let done = self.effects.end(|e| !(settled(e) && on(e)));
            self.settle_ended(done);
            self.flags.derived_dirty = true;
        }
    }

    /// Makes the effects of [`Duration::WhileFullText`] be exactly `wanted`, and says whether that
    /// changed any.
    ///
    /// # Errors
    ///
    /// When the effects or the memos have no room.
    #[cold]
    #[inline(never)]
    pub fn settle_full_texts(
        &mut self,
        t: &GameTable,
        wanted: &[FullText<L>],
    ) -> Result<bool, Full> {
        let stale = |e: &ContinuousEffect<L>| settled(e) && !wanted.iter().any(|text| text.is(e));
        let mut changed = self.effects.of(Kinds::COPY).iter().any(stale);
        if changed {
            let done = self.effects.end(|e| !stale(e));
            self.settle_ended(done);
            self.flags.derived_dirty = true;
        }
        for text in wanted {
            let has = |e: &ContinuousEffect<L>| settled(e) && text.is(e);
            if !self.effects.of(Kinds::COPY).iter().any(has) {
                self.start_full_text(t, text)?;
                changed = true;
            }
        }
        Ok(changed)
    }

    fn start_full_text(&mut self, t: &GameTable, text: &FullText<L>) -> Result<(), Full> {
        let slot = text.on.slot();
        let source = self.card_really_is(slot);
        let o = self.object(slot);
        let (flipped, timestamp) = (o.flags.has(Flag::Flipped), o.timestamp);
        // A card remembers what it is as the effect starts. A token must too, since it outlasts
        // this effect.
        if o.is_token() && !o.flags.has(Flag::Copy) {
            self.remember(slot, Memo::Really(o.card))?;
        }
        self.keep_side(t, slot)?;
        let values = text.text.with_flipped_status(t, flipped);
        let effect = Continuous::Copy(text.on.into(), values);
        self.push_effect(source, effect, Duration::WhileFullText, timestamp)?;
        self.restore_faces();
        self.flags.derived_dirty = true;
        Ok(())
    }
}
