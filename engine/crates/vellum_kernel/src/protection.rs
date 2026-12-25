//! The qualities a permanent has protection from in its layer results ([`Protections`]).
//!
//! Implements: none. Stores which qualities a permanent has protection from.
//! `vellum_rules`' `replacement::protection` reads it for each part of the ability.

use vellum_card::{Colors, SourceClass};

use crate::layout::Layout;
use crate::reference::Permanent;
use crate::state::State;

/// The colors and the classes of source a permanent has protection from, one bit each, as the
/// effects of layer 6 give them and as losing all abilities takes them away. The colors have
/// the bits of [`Colors`], and the classes the four bits above them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Protections(u16);

impl Protections {
    /// Protection from nothing.
    pub const NONE: Protections = Protections(0);

    /// Protection from each of `colors`.
    #[inline]
    #[must_use]
    pub const fn from_colors(colors: Colors) -> Protections {
        Protections((colors.0 & Colors::ALL.0) as u16)
    }

    /// Protection from `class`, or `None` for a class with no bit: a subtype, of which there
    /// are too many, spells, permanents that were cast this turn, and everything. The rules
    /// read those from the face that prints them, and the card table refuses an effect that gives them to anything else.
    #[must_use]
    pub const fn from_class(class: SourceClass) -> Option<Protections> {
        match class {
            SourceClass::Creatures => Some(Protections(1 << 5)),
            SourceClass::Instants => Some(Protections(1 << 6)),
            SourceClass::Artifacts => Some(Protections(1 << 7)),
            SourceClass::Sorceries => Some(Protections(1 << 8)),
            SourceClass::ColoredSpells
            | SourceClass::Spells
            | SourceClass::PermanentsCastThisTurn
            | SourceClass::Subtype(_)
            | SourceClass::Everything => None,
        }
    }

    /// Protection from everything in either.
    #[inline]
    #[must_use]
    pub const fn union(self, other: Protections) -> Protections {
        Protections(self.0 | other.0)
    }

    /// The colors among them.
    #[inline]
    #[must_use]
    #[allow(
        clippy::cast_possible_truncation,
        reason = "the mask keeps the five lowest bits"
    )]
    pub const fn colors(self) -> Colors {
        Colors((self.0 & Colors::ALL.0 as u16) as u8)
    }

    /// The classes of source among them.
    pub fn classes(self) -> impl Iterator<Item = SourceClass> {
        [
            SourceClass::Creatures,
            SourceClass::Instants,
            SourceClass::Artifacts,
            SourceClass::Sorceries,
        ]
        .into_iter()
        .filter(move |&class| Protections::from_class(class).is_some_and(|bit| self.0 & bit.0 != 0))
    }
}

impl<L: Layout> State<L> {
    /// Whether an effect that gives protection applied in the last run of the layers
    /// ([`crate::event::Replaces::PROTECTION`]), so that a permanent may have protection: the
    /// gate of every test of protection. One AND, with no test of whether the layer results
    /// are current, since protection is read from those results.
    #[inline]
    pub fn may_protect(&self) -> bool {
        self.replacing.protects()
    }

    /// The colors and classes of source this permanent has protection from (see [CR 702.16a]).
    /// While no effect gives protection, this reads only [`crate::event::Replaces::PROTECTION`].
    ///
    /// [CR 702.16a]: https://yawgatog.com/resources/magic-rules/#R70216a
    #[inline]
    pub fn protection(&self, permanent: Permanent<L>) -> Protections {
        if !self.may_protect() {
            return Protections::NONE;
        }
        self.derived(permanent.slot()).protection
    }
}
