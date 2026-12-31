//! What a prevention shield keeps when it names its spell and another object or player: the spell's
//! target ([`LinkedRider`]), one chosen source beside the target that its spell deals what it
//! prevents ([`super::ShieldFilter::SourceDealsTo`], [`super::ShieldFilter::SourceDealsToPlayer`]), a
//! player it deals that to ([`super::ShieldFilter::DealsToPlayer`]), or the source whose controller
//! it deals that back to ([`super::ShieldFilter::DealsBack`]).
//!
//! Implements: none. Stores the objects named by the shields of its parent module.

use crate::ids::Seat;
use crate::layout::{Layout, Small};
use crate::object::ObjectRef;
use crate::relayout::slot;
use vellum_card::{AbilityIx, FaceIx};

/// The original spell and its target, packed without padding to keep a Small effect at 24 bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct LinkedRider<L: Layout> {
    objects: Packed<L, 2>,
    pub face: FaceIx,
    pub ability: AbilityIx,
    /// Which prevention instruction of the ability made the shield, for one whose filter is read
    /// again ([`super::FilterAt::instruction`]), and 0 for any other.
    pub instruction: u8,
}

impl<L: Layout> LinkedRider<L> {
    pub fn new(
        spell: ObjectRef<L>,
        target: ObjectRef<L>,
        face: FaceIx,
        ability: AbilityIx,
    ) -> Self {
        Self {
            objects: Packed::new([spell, target]),
            face,
            ability,
            instruction: 0,
        }
    }

    /// The same shield, made by the ability's prevention instruction at `instruction`.
    #[must_use]
    pub fn made_by(self, instruction: u8) -> Self {
        Self {
            instruction,
            ..self
        }
    }

    pub fn spell(self) -> ObjectRef<L> {
        self.objects.at(0)
    }

    pub fn target(self) -> ObjectRef<L> {
        self.objects.at(1)
    }

    /// The same shield about `target`, which the permanent spell it named became
    /// ([`crate::State::carry_spell_shields`]).
    pub(super) fn with_target(self, target: ObjectRef<L>) -> Self {
        Self::new(self.spell(), target, self.face, self.ability).made_by(self.instruction)
    }
}

impl<L: Layout> LinkedRider<L> {
    pub(super) fn relayout<M: Layout>(self) -> LinkedRider<M> {
        LinkedRider {
            objects: self.objects.relayout(),
            face: self.face,
            ability: self.ability,
            instruction: self.instruction,
        }
    }
}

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

/// What a shield keeps that has its spell deal back what it prevents to each source or to that
/// source's controller ([`super::ShieldFilter::Reflects`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ReflectRider<L: Layout = Small> {
    pub spell: ObjectRef<L>,
    pub face: FaceIx,
    /// The ability of that face which deals the damage.
    pub ability: AbilityIx,
    /// The words that the filters of the spell are read through ([`super::FilterAt::words`]).
    pub words: u8,
    /// The instruction of the spell with those filters ([`super::FilterAt::instruction`]).
    pub instruction: u8,
}

impl<L: Layout> ReflectRider<L> {
    /// Where the filters of the damage it is about are written: on the face's spell.
    pub fn at(self) -> super::FilterAt {
        super::FilterAt {
            face: self.face,
            ability: None,
            words: self.words,
            instruction: self.instruction,
        }
    }

    pub(super) fn relayout<M: Layout>(self) -> ReflectRider<M> {
        ReflectRider {
            spell: ObjectRef {
                slot: slot(self.spell.slot),
                incarnation: self.spell.incarnation,
            },
            face: self.face,
            ability: self.ability,
            words: self.words,
            instruction: self.instruction,
        }
    }
}

/// How many bits hold a seat in [`ReturnRider`].
const SEAT_BITS: u32 = 3;
const _: () = assert!(Seat::MAX <= 1 << SEAT_BITS);

/// The spell that made a shield and the source of damage chosen for it ([`super::ShieldFilter::DealsBack`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ReturnRider<L: Layout = Small> {
    objects: Packed<L, 2>,
    /// [`ReturnRider::you`] in the low [`SEAT_BITS`] bits and the instruction that made the shield in
    /// the rest. A byte for each would take a Small effect over 24 bytes.
    you_and_instruction: u8,
    /// The face whose spell made the shield, and the words the spell is read through.
    face: FaceIx,
    pub(super) words: u8,
}

impl<L: Layout> ReturnRider<L> {
    /// `written` is where the shield is written, which the spell of its face says.
    pub fn new(
        spell: ObjectRef<L>,
        you: Seat,
        source: ObjectRef<L>,
        written: super::FilterAt,
    ) -> Self {
        // No text has nearly as many prevention instructions. One past the last number that fits
        // is kept as that number, which names no instruction.
        let instruction = written.instruction.min(u8::MAX >> SEAT_BITS);
        Self {
            objects: Packed::new([spell, source]),
            you_and_instruction: you.get() | instruction << SEAT_BITS,
            face: written.face,
            words: written.words,
        }
    }

    /// The spell that made the shield and deals the damage.
    pub fn spell(self) -> ObjectRef<L> {
        self.objects.at(0)
    }

    /// The source as it was chosen, or the permanent it became if chosen as a permanent spell
    /// ([`crate::state::State::carry_spell_shields`]).
    pub fn source(self) -> ObjectRef<L> {
        self.objects.at(1)
    }

    /// The player who cast the spell, whose damage it is. Nothing else of a resolved spell says so
    /// for as long as the shield waits.
    pub fn you(self) -> Seat {
        Seat::new(self.you_and_instruction & ((1 << SEAT_BITS) - 1))
    }

    /// Where the filter of the sources whose damage is dealt back is written, if the spell has one
    /// ([`vellum_card::Prevention::NextTimeDealtBackIf`]).
    pub fn at(self) -> super::FilterAt {
        super::FilterAt {
            face: self.face,
            ability: None,
            words: self.words,
            instruction: self.you_and_instruction >> SEAT_BITS,
        }
    }

    pub(super) fn with_source(self, source: ObjectRef<L>) -> Self {
        Self::new(self.spell(), self.you(), source, self.at())
    }

    pub(super) fn relayout<M: Layout>(self) -> ReturnRider<M> {
        ReturnRider {
            objects: self.objects.relayout(),
            you_and_instruction: self.you_and_instruction,
            face: self.face,
            words: self.words,
        }
    }
}
