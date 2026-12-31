//! What a face-down permanent remembers of how it was cast.
//!
//! Implements: none. Reads the memos of a face-down spell and the permanent it becomes.

use super::{Kinds, Layout, Memo, State};
use crate::bitboard::Bitboard;
use crate::effects::Affects;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::object::ObjectRef;
use crate::player_set::PlayerSet;
use crate::reference::Permanent;
use crate::state::Zone;
use crate::store::Duration;
use vellum_card::FaceIx;

impl<L: Layout> State<L> {
    /// Records who can examine the cards just exiled face down. See [CR 406.3]: "once a
    /// player is allowed to look at a card exiled face down, that player may continue to look
    /// at that card until it leaves the exile zone or is part of a pile of cards that are
    /// shuffled". A replacement may have moved some cards elsewhere.
    ///
    /// [CR 406.3]: https://yawgatog.com/resources/magic-rules/#R4063
    pub fn allow_exile_look(
        &mut self,
        cards: Bitboard<L::Slot>,
        viewers: PlayerSet,
    ) -> Result<(), Full> {
        if viewers.is_empty() {
            return Ok(());
        }
        for slot in (cards & self.in_zone(Zone::Exile)).iter() {
            let existing = self.memos(slot).iter().find_map(|memo| {
                if let Memo::ExileViewers(existing) = memo {
                    Some(existing)
                } else {
                    None
                }
            });
            let next = match existing {
                Some(existing) => {
                    let combined = existing.union(viewers);
                    if combined == existing {
                        continue;
                    }
                    let done = self
                        .memos
                        .end(|e| !(e.slot == slot && matches!(e.memo, Memo::ExileViewers(_))));
                    self.settle_ended(done);
                    combined
                }
                None => viewers,
            };
            self.remember(slot, Memo::ExileViewers(next))?;
        }
        Ok(())
    }

    /// Whether the player may examine this face-down card in exile. Foretell grants this
    /// permission itself (see [CR 702.143a]): "That player may look at that card as long as
    /// it remains in exile."
    ///
    /// [CR 702.143a]: https://yawgatog.com/resources/magic-rules/#R702143a
    pub fn may_look_in_exile(&self, player: Seat, slot: L::Slot) -> bool {
        (self.object(slot).owner() == Some(player) && self.is_foretold(slot))
            || self
                .memos(slot)
                .iter()
                .any(|memo| matches!(memo, Memo::ExileViewers(viewers) if viewers.contains(player)))
    }

    /// Whether the face-down spell or permanent in `slot` is turned face up as it is used
    /// ([`Memo::TurnsUpWhenUsed`]). With nothing in the game that remembers it, one AND.
    #[inline]
    pub fn turns_up_when_used(&self, slot: L::Slot) -> bool {
        (self.memos).has(Kinds::TURNS_UP, slot, Memo::TurnsUpWhenUsed)
    }

    /// Whether the permanent in `slot` entered by resolving a face-down morph spell.
    pub fn morphed(&self, slot: L::Slot) -> bool {
        self.memos.has(Kinds::MORPHED, slot, Memo::Morphed)
    }

    /// Whether the permanent in `slot` is face down because it was manifested or cloaked, so
    /// that it can be turned face up for its mana cost if its card is a creature card (see
    /// CR 701.40b and see CR 701.58b). Such a permanent remembers it ([`Memo::Manifested`]),
    /// except one manifested by manifest dread, which remembers nothing; and so is any
    /// face-down permanent that is not a face-down spell resolved ([`Memo::Morphed`]) and that no
    /// effect turned face down on the battlefield ([`Memo::TurnedFaceDown`]).
    pub fn manifested(&self, slot: L::Slot) -> bool {
        self.object(slot).face().is_face_down()
            && (self.memos.has(Kinds::MORPHED, slot, Memo::Manifested)
                || !(self.morphed(slot) || self.turned_face_down(slot)))
    }

    /// Whether an effect turned the permanent in `slot` face down on the battlefield
    /// ([`Memo::TurnedFaceDown`]), whether or not it has been turned face up since.
    pub fn turned_face_down(&self, slot: L::Slot) -> bool {
        self.memos.has(Kinds::MORPHED, slot, Memo::TurnedFaceDown)
    }

    /// Turns the face-up `permanent` face down. It stays the same object, with its counters,
    /// damage, attachments and what it chose as it entered, and the effects on it still apply.
    /// It has the characteristics of `face`: [`FaceIx::DOWN`]'s unless the effect lists others
    /// (see [CR 708.2a]): "If a face-up permanent is turned face down by a spell or ability that
    /// doesn’t list any characteristics for that object, it becomes a 2/2 face-down creature with
    /// no text, no name, no subtypes, and no mana cost." The rules decide that it may be turned.
    ///
    /// It gets a new timestamp (see [CR 613.7f]): "A permanent receives a new timestamp each time
    /// it turns face up or face down." Every player saw which card it is and keeps knowing it.
    /// A copy effect that lasts until it is turned face down ends
    /// ([`Duration::UntilTurnedFaceDown`]).
    ///
    /// How it was face down before, if it was, no longer matters (see [CR 701.40a]): "That
    /// permanent is a manifested permanent for as long as it remains face down."
    ///
    /// # Errors
    ///
    /// If the memo store has no room.
    ///
    /// [CR 613.7f]: https://yawgatog.com/resources/magic-rules/#R6137f
    /// [CR 701.40a]: https://yawgatog.com/resources/magic-rules/#R70140a
    /// [CR 708.2a]: https://yawgatog.com/resources/magic-rules/#R7082a
    #[cold]
    #[inline(never)]
    pub fn turn_face_down(&mut self, permanent: Permanent<L>, face: FaceIx) -> Result<(), Full> {
        let slot = permanent.slot();
        debug_assert!(!self.object(slot).face.is_face_down() && face.is_face_down());
        let timestamp = self.take_timestamp();
        let o = self.object_mut(slot);
        o.face = face;
        o.timestamp = timestamp;
        self.restamp_stickers(slot);
        self.flags.derived_dirty = true;
        let done = (self.memos).end(|e| {
            !(e.slot == slot
                && matches!(
                    e.memo,
                    Memo::Morphed | Memo::Manifested | Memo::TurnsUpWhenUsed | Memo::TurnedFaceDown
                ))
        });
        // "Until this creature is turned face down" (see CR 611.2a).
        let on = Affects::object(ObjectRef::from(permanent));
        let copies = self
            .effects
            .end(|e| !(e.duration == Duration::UntilTurnedFaceDown && e.affected == on));
        self.settle_ended(done.and(copies));
        self.remember(slot, Memo::TurnedFaceDown)
    }
}
