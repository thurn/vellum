//! What a prevention shield keeps when it is against one chosen source and its spell also deals
//! what it prevents to the spell's target ([`super::ShieldFilter::SourceDealsTo`],
//! [`super::ShieldFilter::SourceDealsToPlayer`]), or deals it to a player
//! ([`super::ShieldFilter::DealsToPlayer`]) or back to the controller of the source
//! ([`super::ShieldFilter::DealsBack`]).
//!
//! Implements: none. Stores the objects named by the shields of its parent module.

use crate::ids::Seat;
use crate::layout::{Layout, Small};
use crate::object::ObjectRef;
use crate::relayout::slot;
use vellum_card::{AbilityIx, FaceIx};

/// `N` object references without padding: in a [`crate::Small`] game each takes 3 bytes and needs
/// no alignment, where an [`ObjectRef`] takes 4. Three of those leave no room for the tag of
/// [`super::ShieldFilter`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Packed<L: Layout, const N: usize> {
    slots: [L::Slot; N],
    incarnations: [[u8; 2]; N],
}

impl<L: Layout, const N: usize> Packed<L, N> {
    fn new(objects: [ObjectRef<L>; N]) -> Self {
        Self {
            slots: objects.map(|object| object.slot),
            incarnations: objects.map(|object| object.incarnation.to_ne_bytes()),
        }
    }

    fn at(self, place: usize) -> ObjectRef<L> {
        ObjectRef {
            slot: self.slots[place],
            incarnation: u16::from_ne_bytes(self.incarnations[place]),
        }
    }

    fn relayout<M: Layout>(self) -> Packed<M, N> {
        Packed {
            slots: self.slots.map(slot),
            incarnations: self.incarnations,
        }
    }
}

impl<L: Layout, const N: usize> std::hash::Hash for Packed<L, N> {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        // ObjectRef hashes each incarnation relative to the current object for repetition.
        for place in 0..N {
            self.at(place).hash(state);
        }
    }
}

/// The spell that made the shield, the source of damage chosen for it, and the permanent that is
/// the spell's target.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct SourceRider<L: Layout>(Packed<L, 3>);

impl<L: Layout> SourceRider<L> {
    pub fn new(spell: ObjectRef<L>, source: ObjectRef<L>, target: ObjectRef<L>) -> Self {
        Self(Packed::new([spell, source, target]))
    }

    /// The spell that made the shield and deals the damage.
    pub fn spell(self) -> ObjectRef<L> {
        self.0.at(0)
    }

    /// The source as it was chosen, or the permanent it became if chosen as a permanent spell
    /// ([`crate::State::carry_spell_shields`]).
    pub fn source(self) -> ObjectRef<L> {
        self.0.at(1)
    }

    /// The permanent dealt as much as the shield prevents.
    pub fn target(self) -> ObjectRef<L> {
        self.0.at(2)
    }

    /// The same shield against `source`, which the chosen permanent spell became.
    pub(super) fn with_source(self, source: ObjectRef<L>) -> Self {
        Self::new(self.spell(), source, self.target())
    }

    pub(super) fn relayout<M: Layout>(self) -> SourceRider<M> {
        SourceRider(self.0.relayout())
    }
}

/// [`SourceRider`] of a spell whose target is a player.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct SourcePlayerRider<L: Layout> {
    objects: Packed<L, 2>,
    /// The player dealt as much as the shield prevents.
    pub player: Seat,
}

impl<L: Layout> SourcePlayerRider<L> {
    pub fn new(spell: ObjectRef<L>, source: ObjectRef<L>, player: Seat) -> Self {
        Self {
            objects: Packed::new([spell, source]),
            player,
        }
    }

    /// The spell that made the shield and deals the damage.
    pub fn spell(self) -> ObjectRef<L> {
        self.objects.at(0)
    }

    /// As [`SourceRider::source`].
    pub fn source(self) -> ObjectRef<L> {
        self.objects.at(1)
    }

    /// As [`SourceRider::with_source`].
    pub(super) fn with_source(self, source: ObjectRef<L>) -> Self {
        Self::new(self.spell(), source, self.player)
    }

    pub(super) fn relayout<M: Layout>(self) -> SourcePlayerRider<M> {
        SourcePlayerRider {
            objects: self.objects.relayout(),
            player: self.player,
        }
    }
}

/// The original spell and the player who is its second target ([`super::ShieldFilter::DealsToPlayer`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct PlayerRider<L: Layout = Small> {
    pub spell: ObjectRef<L>,
    pub player: Seat,
    pub face: FaceIx,
    pub ability: AbilityIx,
}

/// The spell that made a shield and the source of damage chosen for it ([`super::ShieldFilter::DealsBack`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ReturnRider<L: Layout = Small> {
    pub spell: ObjectRef<L>,
    /// The source as it was chosen, or the permanent it became if chosen as a permanent spell
    /// ([`crate::state::State::carry_spell_shields`]).
    pub source: ObjectRef<L>,
}
