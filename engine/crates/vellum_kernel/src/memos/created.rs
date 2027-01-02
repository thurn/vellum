//! What created a token ([`Memo::CreatedBy`]), and what a copy of a permanent takes from the
//! permanent's memory ([`Inherited`]).
//! Implements: none. Stores the creator for the token's own ability to read.

use super::{Full, Kinds, Layout, Link, LinkKind, Memo, State};
use crate::layout::{Number as _, Small};
use crate::relayout::{Relayout, number};
use crate::store::Duration;
use crate::table::{Capability, GameTable};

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
    /// The permanent itself, where cards are exiled with it in a game that has a token created with
    /// the triggered abilities of "the exiled cards". Those abilities are copiable values of that
    /// token, so a copy of it shares the cards ([`State::share_exiled`]).
    pub exiled: Option<Link<L>>,
}

impl<L: Layout> Inherited<L> {
    /// What a copy of most permanents takes: nothing.
    pub const NOTHING: Self = Inherited {
        x: L::Count::ZERO,
        creator: None,
        exiled: None,
    };

    /// An X alone.
    #[inline]
    pub const fn x(x: L::Count) -> Self {
        Inherited {
            x,
            creator: None,
            exiled: None,
        }
    }
}

impl<L: Layout> Relayout for Inherited<L> {
    type In<M: Layout> = Inherited<M>;

    fn relayout<M: Layout>(&self) -> Inherited<M> {
        Inherited {
            x: number(self.x),
            creator: self.creator.map(Link::relayout),
            exiled: self.exiled.map(Link::relayout),
        }
    }
}

impl<L: Layout> State<L> {
    /// What the permanent in `slot` remembers that a copy of it may take: its X, its creator and
    /// the cards exiled with it, whether or not its copiable values read them.
    #[inline]
    pub fn inherited(&self, t: &GameTable, slot: L::Slot) -> Inherited<L> {
        Inherited {
            x: self.x_of(slot),
            creator: self.creator_link(slot),
            exiled: if t.can(Capability::LendsTriggers) {
                self.exiler_link(slot)
            } else {
                None
            },
        }
    }

    /// The link that the cards exiled with the object in `slot` have to it, if there are any.
    #[cold]
    #[inline(never)]
    fn exiler_link(&self, slot: L::Slot) -> Option<Link<L>> {
        let source = self.object_ref(slot);
        (!self.linked(LinkKind::ExiledWith, source).is_empty()).then(|| Link::to(source))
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

    /// The link of the [`Memo::CreatedBy`] of the object in `slot`, current or not, or the
    /// creator brought by an active temporary copy effect on it.
    #[inline]
    fn creator_link(&self, slot: L::Slot) -> Option<Link<L>> {
        if let Some((_, creator)) = self.copied_inherited(slot) {
            return creator;
        }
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
    /// what goes with those values: an X, a creator or the cards it shares, in place of any it
    /// remembered. For a copy effect with a duration, the X and creator are stored beside the copy
    /// effect ([`crate::effects::Payload::CopiedInherited`]) so that ending the copy restores the
    /// permanent's own values.
    ///
    /// # Errors
    ///
    /// If the memo or effects store has no room.
    #[cold]
    #[inline(never)]
    pub fn inherit(
        &mut self,
        t: &GameTable,
        slot: L::Slot,
        inherited: Inherited<L>,
    ) -> Result<(), Full> {
        if let Some(from) = inherited.exiled {
            self.inherit_exiled(t, slot, from)?;
        }
        if let Some(copy) = self
            .effects
            .latest_copy_of(slot, &|d| d != Duration::WhileFullText)
            .filter(|e| e.duration != Duration::Indefinite)
        {
            let (source, affected, duration, timestamp) =
                (copy.source, copy.affected, copy.duration, copy.timestamp);
            if !inherited.x.is_zero()
                || inherited.creator.is_some()
                || !self.x_of(slot).is_zero()
                || self.creator_link(slot).is_some()
            {
                self.push_copied_inherited(
                    source,
                    affected,
                    duration,
                    timestamp,
                    inherited.x,
                    inherited.creator,
                )?;
            }
            return Ok(());
        }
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

    /// Has the permanent in `slot`, now a copy of a token that shares the cards exiled with `from`,
    /// share them too. It no longer shares those of another such token that it was, and keeps the
    /// cards that its own card's abilities exiled.
    fn inherit_exiled(&mut self, t: &GameTable, slot: L::Slot, from: Link<L>) -> Result<(), Full> {
        let to = self.object_ref(slot);
        if from.is(to) {
            return Ok(());
        }
        let (card, _) = self.definition(slot).record(t);
        let had = self.linked(LinkKind::ExiledWith, to)
            & (self.memos).remembering(Kinds::EXILED_WITH, Memo::ExiledByAbilityOf(card));
        self.unlink(LinkKind::ExiledWith, had, to);
        self.share_exiled(from, to)
    }
}
