//! What created a token ([`Memo::CreatedBy`]), and what a copy of a permanent takes from the
//! permanent's memory ([`Inherited`]).
//! Implements: none. Stores the creator for the token's own ability to read.

use super::{Full, Kinds, Layout, Link, Memo, State};
use crate::layout::{Number as _, Small};
use crate::relayout::{Relayout, number};

/// What a permanent remembers that the abilities among its copiable values read, so that a copy of
/// the permanent remembers it too.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Inherited<L: Layout = Small> {
    /// The X of an X/X token ([`vellum_card::Ability::sized_by_x`]), or the starting loyalty a copy
    /// effect set. 0 for any other permanent.
    pub x: L::Count,
    /// The permanent that created the token, where an ability of the token names it (see
    /// [CR 201.5a]): "A copy of that token would also have an ability that referred only to the
    /// Gutter Grime that created the original token."
    ///
    /// [CR 201.5a]: https://yawgatog.com/resources/magic-rules/#R2015a
    pub creator: Option<Link<L>>,
}

impl<L: Layout> Inherited<L> {
    /// What a copy of most permanents takes: nothing.
    pub const NOTHING: Self = Inherited {
        x: L::Count::ZERO,
        creator: None,
    };

    /// An X alone.
    #[inline]
    pub const fn x(x: L::Count) -> Self {
        Inherited { x, creator: None }
    }
}

impl<L: Layout> Relayout for Inherited<L> {
    type In<M: Layout> = Inherited<M>;

    fn relayout<M: Layout>(&self) -> Inherited<M> {
        Inherited {
            x: number(self.x),
            creator: self.creator.map(Link::relayout),
        }
    }
}

impl<L: Layout> State<L> {
    /// What the permanent in `slot` remembers that a copy of it may take: its X and its creator,
    /// whether or not its copiable values read them.
    #[inline]
    pub fn inherited(&self, slot: L::Slot) -> Inherited<L> {
        Inherited {
            x: self.x_of(slot),
            creator: self.creator_link(slot),
        }
    }

    /// The permanent whose ability created the token in `slot`, or created the token that it is a
    /// copy of, while that permanent is on the battlefield ([`Memo::CreatedBy`]). A creator that
    /// left and returned is a new object (see CR 400.7), and one that is phased out is treated as
    /// though it does not exist (see CR 702.26b). With no such token in the game, one AND.
    #[inline]
    pub fn created_by(&self, slot: L::Slot) -> Option<L::Slot> {
        let creator = self.creator_link(slot)?;
        (creator.is(self.object_ref(creator.slot))
            && self.battlefield_position(creator.slot).is_some())
        .then_some(creator.slot)
    }

    /// The link of the [`Memo::CreatedBy`] of the object in `slot`, current or not.
    #[inline]
    fn creator_link(&self, slot: L::Slot) -> Option<Link<L>> {
        if self.memos.kinds.0 & Kinds::PUT_WITH == 0 {
            return None;
        }
        self.memos.find(Kinds::PUT_WITH, slot, |memo| {
            if let Memo::CreatedBy(link) = memo {
                Some(link)
            } else {
                None
            }
        })
    }

    /// Has the permanent in `slot`, which a copy effect gave the copiable values of another, remember
    /// what goes with those values: an X or a creator in place of any it remembered.
    ///
    /// # Errors
    ///
    /// If the memo store has no room.
    #[cold]
    #[inline(never)]
    pub fn inherit(&mut self, slot: L::Slot, inherited: Inherited<L>) -> Result<(), Full> {
        if !inherited.x.is_zero() {
            self.take_x(slot, inherited.x)?;
        }
        let Some(creator) = inherited.creator else {
            return Ok(());
        };
        let done = (self.memos).end(|e| !(e.slot == slot && matches!(e.memo, Memo::CreatedBy(_))));
        self.settle_ended(done);
        self.remember(slot, Memo::CreatedBy(creator))
    }
}
