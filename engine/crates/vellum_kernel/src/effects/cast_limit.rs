//! Permissions to play cards that allow a number of them between them, as "you may cast an instant or
//! sorcery spell from among those exiled cards" allows one ([`CastLimit`]).
//!
//! Each card has a [`Permission`](super::Permission) of its own, and those one instruction gave
//! together share a limit. A cast under one of them uses the limit up by one, and the last ends the
//! others ([`State::use_up_cast_limit`]). So does a land played under one of those that "you may play
//! one of those cards" gives. Two instructions, such as the same ability activated
//! twice, have limits of their own.
//!
//! An instruction about the cards exiled with a permanent also covers the cards that become exiled
//! with it later. An entry on the permanent ([`Payload::CastExiledWith`]) keeps its terms for them,
//! and shares the limit.
//!
//! Implements: none. Counts and ends entries for the rules that read them.

use std::fmt::Debug;
use std::hash::{Hash, Hasher};
use std::num::{NonZeroU8, NonZeroU32};

use crate::fit::Misfit;
use crate::fixed::Full;
use crate::layout::{Layout, Queue as _, Small};
use crate::object::ObjectRef;
use crate::state::State;

use super::{Affects, Kinds, Payload, Permission, Permitted};

/// The bit representation of a [`CastLimit`] for one [`Layout`]: one byte in [`Small`] (16
/// groups of up to 15 cards) and four bytes in [`crate::layout::Large`] (`2^28` groups of up
/// to 15 cards).
pub trait CastLimitBits: Copy + Debug + Eq + Send + Sync + 'static {
    /// How many distinct groups of permissions can be in the game at once.
    const GROUPS: u32;

    /// Packs `group` (`< Self::GROUPS`) and `left` (`1..=15`) into a non-zero value, or returns
    /// `None` when `left` is 0.
    fn pack(group: u32, left: u8) -> Option<Self>;

    /// The group number packed in this value.
    fn group(self) -> u32;

    /// How many more cards may be played (`1..=15`).
    fn left(self) -> u8;
}

impl CastLimitBits for NonZeroU8 {
    const GROUPS: u32 = 16;

    #[inline]
    fn pack(group: u32, left: u8) -> Option<Self> {
        debug_assert!(group < Self::GROUPS && left <= CastLimit::<Small>::LEFT);
        if left == 0 {
            return None;
        }
        #[allow(
            clippy::cast_possible_truncation,
            reason = "group < 16 fits in the high four bits of a u8."
        )]
        NonZeroU8::new(((group as u8) << 4) | left)
    }

    #[inline]
    fn group(self) -> u32 {
        u32::from(self.get() >> 4)
    }

    #[inline]
    fn left(self) -> u8 {
        self.get() & CastLimit::<Small>::LEFT
    }
}

impl CastLimitBits for NonZeroU32 {
    const GROUPS: u32 = 1 << 28;

    #[inline]
    fn pack(group: u32, left: u8) -> Option<Self> {
        debug_assert!(group < Self::GROUPS && left <= CastLimit::<Small>::LEFT);
        if left == 0 {
            return None;
        }
        NonZeroU32::new((group << 4) | u32::from(left))
    }

    #[inline]
    fn group(self) -> u32 {
        self.get() >> 4
    }

    #[inline]
    fn left(self) -> u8 {
        #[allow(
            clippy::cast_possible_truncation,
            reason = "masked to the low four bits (0..=15)."
        )]
        let left = (self.get() & u32::from(CastLimit::<Small>::LEFT)) as u8;
        left
    }
}

/// How many more cards may be played, as spells or lands, under a group of permissions.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CastLimit<L: Layout = Small>(L::CastLimitBits);

const _: () =
    assert!(size_of::<CastLimit<Small>>() == 1 && size_of::<Option<CastLimit<Small>>>() == 1);

impl<L: Layout> Hash for CastLimit<L> {
    fn hash<H: Hasher>(&self, h: &mut H) {
        (self.group(), self.left()).hash(h);
    }
}

impl<L: Layout> CastLimit<L> {
    /// The bits of the cards left, of which there is always one. The bits above are the number
    /// that tells the group from the others there are.
    const LEFT: u8 = 0b1111;

    fn new(group: u32, left: u8) -> Option<CastLimit<L>> {
        L::CastLimitBits::pack(group, left).map(CastLimit)
    }

    pub(crate) fn group(self) -> u32 {
        self.0.group()
    }

    /// How many more cards may be played.
    #[must_use]
    pub fn left(self) -> u8 {
        self.0.left()
    }

    /// Whether layout `M` can represent this limit's group number.
    pub(crate) fn fits<M: Layout>(self) -> Result<(), Misfit> {
        if self.group() < M::CastLimitBits::GROUPS {
            Ok(())
        } else {
            Err(Misfit::ValueOutOfRange {
                quantity: "cast limit group",
                value: i64::from(self.group()),
                min: 0,
                max: i64::from(M::CastLimitBits::GROUPS) - 1,
            })
        }
    }

    /// Converts this limit to layout `M` after [`CastLimit::fits`] has confirmed its group fits.
    pub(crate) fn relayout<M: Layout>(self) -> CastLimit<M> {
        CastLimit::new(self.group(), self.left())
            .expect("CastLimit::fits checked that the group fits in M")
    }
}

impl<L: Layout> Payload<L> {
    /// The terms of the permission it is, or that it gives to cards exiled later.
    fn permission_mut(&mut self) -> Option<&mut Permission<L>> {
        if let Payload::Cast(terms) | Payload::CastExiledWith(terms) = self {
            Some(terms)
        } else {
            None
        }
    }

    /// The limit of that permission.
    fn cast_limit(mut self) -> Option<CastLimit<L>> {
        self.permission_mut().and_then(|terms| terms.limit())
    }
}

impl<L: Layout> State<L> {
    /// The permissions that each card exiled with the permanent `source` gets as it is exiled
    /// ([`Payload::CastExiledWith`]), in the order they began. `card` in each is the permanent.
    pub fn permissions_for_exiled_with(
        &self,
        source: ObjectRef<L>,
    ) -> impl Iterator<Item = Permitted<L>> + '_ {
        let affected = Affects::object(source);
        self.effects.of(Kinds::CAST).iter().filter_map(move |e| {
            let Payload::CastExiledWith(terms) = e.payload else {
                return None;
            };
            (e.affected == affected).then_some(Permitted {
                card: source,
                terms,
                duration: e.duration,
                source: e.source,
            })
        })
    }

    /// A limit of `most` cards for permissions about to start together, from 1 to
    /// [`vellum_card::CastTerms::MOST_CASTS`], with a number no permission in the game has.
    ///
    /// # Errors
    ///
    /// [`Full`] when all group numbers of layout `L` are in the game at once (16 in [`Small`],
    /// `2^28` in [`crate::layout::Large`]).
    #[cold]
    #[inline(never)]
    pub fn new_cast_limit(&self, most: u8) -> Result<CastLimit<L>, Full> {
        let mut taken_low = 0_u64;
        let mut count = 0_usize;
        for e in self.effects.of(Kinds::CAST) {
            if let Some(limit) = e.payload.cast_limit() {
                count += 1;
                let group = limit.group();
                if group < 64 {
                    taken_low |= 1_u64 << group;
                }
            }
        }
        let free = taken_low.trailing_ones();
        if free < 64 {
            return (free < L::CastLimitBits::GROUPS)
                .then(|| CastLimit::new(free, most))
                .flatten()
                .ok_or_else(Full::here);
        }
        // Only reachable in `Large` when all groups `0..64` are active. At most `count` groups
        // are taken, so at least one number in `0..=count` is free unless every group is taken.
        let search = count.min(L::CastLimitBits::GROUPS as usize - 1);
        let mut taken = vec![0_u64; search / 64 + 1];
        for e in self.effects.of(Kinds::CAST) {
            if let Some(limit) = e.payload.cast_limit() {
                let group = limit.group() as usize;
                if group <= search {
                    taken[group / 64] |= 1_u64 << (group % 64);
                }
            }
        }
        for (word_ix, &word) in taken.iter().enumerate() {
            if word != u64::MAX {
                let group = u32::try_from(word_ix * 64 + word.trailing_ones() as usize)
                    .map_err(|_| Full::here())?;
                return (group < L::CastLimitBits::GROUPS)
                    .then(|| CastLimit::new(group, most))
                    .flatten()
                    .ok_or_else(Full::here);
            }
        }
        Err(Full::here())
    }

    /// Counts a card played under a permission with `limit`: the other permissions of its group
    /// allow one card fewer, and end if that leaves none. The permission of a land being played, the
    /// object `played`, stays until the land leaves its zone, since it says how the land enters.
    #[cold]
    #[inline(never)]
    pub fn use_up_cast_limit(&mut self, limit: CastLimit<L>, played: Option<ObjectRef<L>>) {
        let played = played.map(Affects::object);
        let less = CastLimit::new(limit.group(), limit.left() - 1);
        for e in self.effects.entries.as_mut_slice() {
            if let Some(terms) = e.payload.permission_mut()
                && terms.limit() == Some(limit)
                && less.is_some()
            {
                terms.plays = terms.plays.limited(less);
            }
        }
        if less.is_none() {
            let done = (self.effects)
                .end(|e| e.payload.cast_limit() != Some(limit) || Some(e.affected) == played);
            self.settle_ended(done);
        }
    }
}
