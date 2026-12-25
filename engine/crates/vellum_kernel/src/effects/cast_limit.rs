//! Permissions to play cards that allow a number of them between them, as "you may cast an instant or
//! sorcery spell from among those exiled cards" allows one ([`CastLimit`]).
//!
//! Each card has a [`Permission`](super::Permission) of its own, and those one instruction gave
//! together share a limit. A cast under one of them uses the limit up by one, and the last ends the
//! others ([`State::use_up_cast_limit`]). So does a land played under one of those that "you may play
//! one of those cards" gives. Two instructions, such as the same ability activated
//! twice, have limits of their own.
//!
//! Implements: none. Counts and ends entries for the rules that read them.

use std::num::NonZeroU8;

use crate::fixed::Full;
use crate::layout::{Layout, Queue as _};
use crate::object::ObjectRef;
use crate::state::State;

use super::{Affects, Payload};

/// How many more cards may be played, as spells or lands, under a group of permissions.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct CastLimit(NonZeroU8);

impl CastLimit {
    /// The bits of the cards left, of which there is always one. The bits above are the number
    /// that tells the group from the others there are.
    const LEFT: u8 = 0b1111;
    const GROUPS: u8 = 16;

    fn new(group: u8, left: u8) -> Option<CastLimit> {
        debug_assert!(group < CastLimit::GROUPS && left <= CastLimit::LEFT);
        let bits = NonZeroU8::new((group << 4) | left)?;
        (left > 0).then_some(CastLimit(bits))
    }

    fn group(self) -> u8 {
        self.0.get() >> 4
    }

    /// How many more cards may be played.
    #[must_use]
    pub fn left(self) -> u8 {
        self.0.get() & CastLimit::LEFT
    }
}

impl<L: Layout> State<L> {
    /// A limit of `most` cards for permissions about to start together, from 1 to
    /// [`vellum_card::CastTerms::MOST_CASTS`], with a number no permission in the game has.
    ///
    /// # Errors
    ///
    /// [`Full`] when 16 such groups of permissions are in the game at once.
    #[cold]
    #[inline(never)]
    pub fn new_cast_limit(&self, most: u8) -> Result<CastLimit, Full> {
        let taken = (self.cast_permissions())
            .filter_map(|p| p.terms.limit())
            .fold(0_u16, |taken, limit| taken | 1 << limit.group());
        (0..CastLimit::GROUPS)
            .find(|group| taken & 1 << group == 0)
            .and_then(|group| CastLimit::new(group, most))
            .ok_or(Full::here())
    }

    /// Counts a card played under a permission with `limit`: the other permissions of its group
    /// allow one card fewer, and end if that leaves none. The permission of a land being played, the
    /// object `played`, stays until the land leaves its zone, since it says how the land enters.
    #[cold]
    #[inline(never)]
    pub fn use_up_cast_limit(&mut self, limit: CastLimit, played: Option<ObjectRef<L>>) {
        let played = played.map(Affects::object);
        let less = CastLimit::new(limit.group(), limit.left() - 1);
        for e in self.effects.entries.as_mut_slice() {
            if let Payload::Cast(terms) = &mut e.payload
                && terms.limit() == Some(limit)
                && less.is_some()
            {
                terms.plays = terms.plays.limited(less);
            }
        }
        if less.is_none() {
            let done = (self.effects).end(|e| {
                !matches!(e.payload, Payload::Cast(terms) if terms.limit() == Some(limit))
                    || Some(e.affected) == played
            });
            self.settle_ended(done);
        }
    }
}
