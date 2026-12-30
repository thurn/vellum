//! Exchanged text boxes: the entries of the Effects store that give a permanent the rules text of
//! another in place of its own ([`Continuous::RulesText`]).
//!
//! An entry holds the text as copiable values ([`Copiable::rules_text_alone`]), of which only the
//! abilities count: a reader finds them as it finds those of the cards under a merged permanent
//! ([`Copiable::merged_faces`]), beside the abilities of the permanent's own face, which the layers
//! mark as lost. The permanent's name, mana cost, color, types, power and toughness are still its
//! own, and so are its copiable values (see [CR 707.2]): "Other effects (including type-changing
//! and text-changing effects), status, counters, and stickers are not copied." So a copy of the
//! permanent has the text it was printed with, and a permanent that becomes a copy of something
//! keeps the text it took.
//!
//! The latest entry on a permanent is the one in force (see [CR 613.7]): "An effect with an earlier
//! timestamp is applied before an effect with a later timestamp." An entry holds the text as it was
//! when the exchange happened, so nothing that happens to the other permanent later changes it.
//!
//! Implements: none. Stores the texts that the rules exchange.
//!
//! [CR 707.2]: https://yawgatog.com/resources/magic-rules/#R7072
//! [CR 613.7]: https://yawgatog.com/resources/magic-rules/#R6137

use super::{Affects, Kinds, Payload};
use crate::fixed::Full;
use crate::layout::{Layout, Queue};
use crate::object::Flag;
use crate::query::Copiable;
use crate::stack::AS_PRINTED;
use crate::state::State;
use crate::table::GameTable;

impl<L: Layout> State<L> {
    /// The rules text that an exchange gave the permanent in `slot` in place of its own, if one did
    /// and lasts. None while the text of a graveyard's top card is in its place
    /// ([`State::has_full_text`]). One AND while no text change is in force.
    #[inline]
    pub fn exchanged_text(&self, slot: L::Slot) -> Option<Copiable<L>> {
        if self.effects.kinds.0 & Kinds::TEXT == 0 {
            return None;
        }
        if self.has_full_text(slot) {
            return None;
        }
        self.latest_rules_text(slot).map(|(_, text)| text)
    }

    /// The values whose abilities the object in `slot` has beside those of its face: the text it
    /// took in an exchange ([`State::exchanged_text`]), or else its copiable values, for the cards
    /// merged under it and for what copy exceptions give it.
    #[inline]
    pub fn text_values(&self, slot: L::Slot) -> Copiable<L> {
        self.exchanged_text(slot)
            .unwrap_or_else(|| self.copiable(slot))
    }

    /// Whether the permanent in `slot` may have an ability of its own that is not on its face, in
    /// its [`State::text_values`].
    #[inline]
    pub fn has_text_beyond_face(&self, slot: L::Slot) -> bool {
        self.object(slot).flags.has(Flag::Copy) || self.exchanged_text(slot).is_some()
    }

    /// The latest exchanged text on the object in `slot`, with its place in the order that effects
    /// apply in.
    #[cold]
    #[inline(never)]
    pub(super) fn latest_rules_text(&self, slot: L::Slot) -> Option<((u16, usize), Copiable<L>)> {
        (self.effects.entries.iter().enumerate())
            .filter_map(|(at, e)| match (e.affected, e.payload) {
                (Affects::Object { slot: on, .. }, Payload::RulesText(text)) if on == slot => {
                    Some(((e.timestamp, at), text))
                }
                _ => None,
            })
            .max_by_key(|&(at, _)| at)
    }

    /// The rules text of the object in `slot` as it is now, for an exchange to give to another
    /// permanent: that of its face and of the cards merged under it with the abilities that copy
    /// exceptions gave it, or the text it took itself, each read through the text changes on it. The
    /// abilities that other effects gave it are no part of its text.
    ///
    /// # Errors
    ///
    /// [`Full`] past what the layout holds.
    #[cold]
    #[inline(never)]
    pub fn rules_text(&mut self, t: &GameTable, slot: L::Slot) -> Result<Copiable<L>, Full> {
        let words = self.words_of_its_own(slot);
        let text = self.text_values(slot).rules_text_alone(t)?;
        match self.capture_ability_words(words)? {
            AS_PRINTED => Ok(text),
            words => text.with_words_kept(words),
        }
    }
}
