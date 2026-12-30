//! The links of spells: the objects that say where a spell goes as it resolves, the creatures
//! tapped to pay for it, and a link that passes on when a spell becomes a permanent or a card
//! exiled with one object is exiled with another.
//!
//! Implements: none. Names the objects for the rules' linked abilities to read.

use super::{Link, Memo, generation};
use crate::bitboard::Bitboard;
use crate::fixed::Full;
use crate::layout::{Layout, Queue};
use crate::memos::Kinds;
use crate::object::ObjectRef;

impl<L: Layout> crate::state::State<L> {
    /// The original source of a spell's delayed return, even after that source
    /// leaves (see CR 603.7e). A stored link is less than 256 incarnations old:
    /// [`Self::forget_links_to`] removes it before its generation can repeat.
    pub fn return_source(&self, spell: L::Slot) -> Option<ObjectRef<L>> {
        self.memos(spell).iter().find_map(|memo| {
            let Memo::ReturnSource(link) = memo else {
                return None;
            };
            Some(self.object_linked(link))
        })
    }

    /// The player whom an effect lets exile `spell` as it resolves ([`Memo::ExileOfferedTo`]), or
    /// none.
    #[inline]
    pub fn exile_offered_to(&self, spell: ObjectRef<L>) -> Option<crate::ids::Seat> {
        if !self.is_current(spell) {
            return None;
        }
        self.memos(spell.slot).iter().find_map(|memo| {
            if let Memo::ExileOfferedTo(player) = memo {
                Some(player)
            } else {
                None
            }
        })
    }

    /// The objects that offer to exile `spell` as it resolves ([`Memo::ExileOfferedBy`]), in the
    /// order their effects began. One may have left since.
    pub fn exile_offered_by(&self, spell: L::Slot) -> impl Iterator<Item = ObjectRef<L>> {
        let entries = self.memos.entries.as_slice().iter();
        entries.filter_map(move |e| {
            if let Memo::ExileOfferedBy(link) = e.memo
                && e.slot == spell
            {
                Some(self.object_linked(link))
            } else {
                None
            }
        })
    }

    /// The objects whose abilities have `spell` exiled and linked to them as it resolves
    /// ([`Memo::ExilesAsResolves`]), in the order the abilities resolved. Each is named even after
    /// it has left its zone, as [`Self::return_source`] names its source.
    pub fn exilers_as_resolves(&self, spell: L::Slot) -> impl Iterator<Item = ObjectRef<L>> + '_ {
        (self.memos.of(Kinds::CONVOKED).iter()).filter_map(move |e| {
            if let Memo::ExilesAsResolves(link) = e.memo {
                (e.slot == spell).then(|| self.object_linked(link))
            } else {
                None
            }
        })
    }

    /// The object that `link` was made to, even after it has left its slot.
    fn object_linked(&self, link: Link<L>) -> ObjectRef<L> {
        let mut object = self.object_ref(link.slot);
        let age = generation(object.incarnation).wrapping_sub(link.generation);
        object.incarnation -= u16::from(age);
        object
    }

    /// Re-points every [`Memo::Convoked`] naming `spell` at the `permanent` it resolved into.
    /// With no convoke memo in the game, one AND.
    #[inline]
    pub fn repoint_convoked(&mut self, spell: ObjectRef<L>, permanent: ObjectRef<L>) {
        if self.memos.kinds.0 & Kinds::CONVOKED != 0 {
            self.repoint_convoked_of(spell, permanent);
        }
    }

    /// The rare path of [`State::repoint_convoked`], out of line.
    #[cold]
    #[inline(never)]
    fn repoint_convoked_of(&mut self, spell: ObjectRef<L>, permanent: ObjectRef<L>) {
        let from = Memo::Convoked(Link::to(spell));
        let to = Memo::Convoked(Link::to(permanent));
        for e in self.memos.entries.as_mut_slice() {
            if e.memo == from {
                e.memo = to;
            }
        }
    }

    /// Re-points every [`Memo::ExiledWith`] naming `spell` at the `permanent` it resolved
    /// into: the cards exiled to pay its cost are exiled with that permanent
    /// (see [CR 607.2q](https://yawgatog.com/resources/magic-rules/#R6072q)): "The second ability
    /// refers only to cards exiled to pay the cost of the spell that became that permanent."
    /// With no card exiled with anything, one AND.
    #[inline]
    pub fn repoint_exiled_with(&mut self, spell: ObjectRef<L>, permanent: ObjectRef<L>) {
        if self.memos.kinds.0 & Kinds::EXILED_WITH != 0 {
            self.repoint_exiled_with_of(spell, permanent);
        }
    }

    /// The rare path of [`State::repoint_exiled_with`], out of line.
    #[cold]
    #[inline(never)]
    fn repoint_exiled_with_of(&mut self, spell: ObjectRef<L>, permanent: ObjectRef<L>) {
        self.relink_exiled_of(Link::to(spell), permanent);
    }

    /// The link of a crafted card in exile to the permanent it was: craft's cost exiles its
    /// own permanent and links the card to it, as it links the materials (see
    /// [CR 702.167c](https://yawgatog.com/resources/magic-rules/#R702167c)): "This refers to
    /// cards in exile that were exiled to pay the activation cost of the craft ability that
    /// put this permanent onto the battlefield." No other card is exiled with an earlier
    /// object in its own slot. With no card exiled with anything, one AND.
    #[inline]
    pub fn crafted_from(&self, card: L::Slot) -> Option<Link<L>> {
        if self.memos.kinds.0 & Kinds::EXILED_WITH == 0 {
            return None;
        }
        self.memos(card).iter().find_map(|memo| {
            if let Memo::ExiledWith(link) = memo
                && link.slot == card
            {
                Some(link)
            } else {
                None
            }
        })
    }

    /// The materials that were exiled to craft the card in `card`, itself still in exile
    /// ([`State::crafted_from`]).
    pub(crate) fn materials_to_craft(&self, card: L::Slot) -> Bitboard<L::Slot> {
        self.crafted_from(card).map_or(Bitboard::EMPTY, |from| {
            (self.memos).remembering(Kinds::EXILED_WITH, Memo::ExiledWith(from))
                & (self.memos).remembering(Kinds::EXILED_WITH, Memo::CraftMaterial)
        })
    }

    /// Moves every [`Memo::ExiledWith`] link to `from` to the object `to`: the materials of a
    /// crafted card are exiled with the permanent it returns as (see CR 702.167c), and the
    /// cards exiled to pay for a spell with the permanent the spell became
    /// ([`State::repoint_exiled_with`]). With no card exiled with anything, one AND.
    #[inline]
    pub fn relink_exiled(&mut self, from: Link<L>, to: ObjectRef<L>) {
        if self.memos.kinds.0 & Kinds::EXILED_WITH != 0 {
            self.relink_exiled_of(from, to);
        }
    }

    /// Has every card exiled with `from` be exiled with `to` as well: a token that takes the
    /// abilities of "the exiled cards" shares them with the permanent whose cost exiled them
    /// (see [CR 607.2a]), and each of several such tokens shares them all.
    ///
    /// [CR 607.2a]: https://yawgatog.com/resources/magic-rules/#R6072a
    #[cold]
    #[inline(never)]
    pub fn share_exiled(&mut self, from: Link<L>, to: ObjectRef<L>) -> Result<(), Full> {
        let from = Memo::ExiledWith(from);
        let cards: Bitboard<L::Slot> = (self.memos.entries.as_slice().iter())
            .filter(|e| e.memo == from)
            .map(|e| e.slot)
            .collect();
        for slot in cards.iter() {
            self.remember(slot, Memo::ExiledWith(Link::to(to)))?;
        }
        Ok(())
    }

    /// The rare path of [`State::relink_exiled`], out of line.
    #[cold]
    #[inline(never)]
    fn relink_exiled_of(&mut self, from: Link<L>, to: ObjectRef<L>) {
        let (from, to) = (Memo::ExiledWith(from), Memo::ExiledWith(Link::to(to)));
        for e in self.memos.entries.as_mut_slice() {
            if e.memo == from {
                e.memo = to;
            }
        }
        // The permanent's own abilities may read the cards as the layers apply.
        if self.layers_read_linked() {
            self.flags.derived_dirty = true;
        }
    }

    /// The permanent chosen to be sacrificed for the emerge cost, or tapped for the harmonize
    /// cost, of `spell`, the spell being cast ([`Memo::ReducedWith`]). With no convoke, emerge
    /// or harmonize memo in the game, one AND.
    #[inline]
    pub fn chosen_for_reduction(&self, spell: ObjectRef<L>) -> Option<L::Slot> {
        if self.memos.kinds.0 & Kinds::CONVOKED == 0 {
            return None;
        }
        let chosen = (self.memos).remembering(Kinds::CONVOKED, Memo::ReducedWith(Link::to(spell)));
        chosen.iter().next()
    }

    /// Every permanent chosen to be sacrificed for the cost of `spell`, the spell being cast,
    /// where its cast may sacrifice any number of them: each has its [`Memo::ReducedWith`].
    #[inline]
    pub fn reductions_chosen(&self, spell: ObjectRef<L>) -> Bitboard<L::Slot> {
        if self.memos.kinds.0 & Kinds::CONVOKED == 0 {
            return Bitboard::EMPTY;
        }
        (self.memos).remembering(Kinds::CONVOKED, Memo::ReducedWith(Link::to(spell)))
    }

    /// Ends the [`Memo::ReducedWith`] naming `spell` once its creature is tapped for the
    /// harmonize cost: the creature stays, and nothing reads the memo after the cost is paid.
    #[cold]
    #[inline(never)]
    pub fn forget_reduced(&mut self, spell: ObjectRef<L>) {
        let target = Memo::ReducedWith(Link::to(spell));
        let done = self.memos.end(|e| e.memo != target);
        self.settle_ended(done);
    }

    /// Ends every [`Memo::Convoked`] naming `spell` when it leaves the stack without becoming
    /// a permanent. With no convoke memo in the game, one AND.
    #[inline]
    pub(crate) fn forget_convoked(&mut self, spell: ObjectRef<L>) {
        if self.memos.kinds.0 & Kinds::CONVOKED != 0 {
            self.forget_convoked_of(spell);
        }
    }

    /// The rare path of [`State::forget_convoked`], out of line.
    #[cold]
    #[inline(never)]
    fn forget_convoked_of(&mut self, spell: ObjectRef<L>) {
        let target = Memo::Convoked(Link::to(spell));
        let done = self.memos.end(|e| e.memo != target);
        self.settle_ended(done);
    }
}
