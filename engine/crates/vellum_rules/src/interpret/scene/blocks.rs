//! The creatures that others blocked, or were in a block with, before now.
//!
//! Implements: none. Resolves references for the instructions that name them.

use vellum_card::{Filter, Objects, Types};

use super::Scene;
use crate::bitboard::Bitboard;
use crate::layout::Layout;
use crate::state::ObjectRef;

impl<L: Layout> Scene<'_, L> {
    /// The creatures on the battlefield that `met` gives of each object `named` names. A target, a
    /// carried object and the source are named even after they have left
    /// (see [CR 608.2h]): "the effect uses the object's last known information".
    ///
    /// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
    #[cold]
    #[inline(never)]
    pub(super) fn met_in_blocks(
        &self,
        named: Objects,
        met: &dyn Fn(ObjectRef<L>) -> Bitboard<L::Slot>,
    ) -> Bitboard<L::Slot> {
        let s = self.s;
        let creatures = if let Objects::Target(spec) = named {
            (self.targets(spec))
                .filter_map(|(_, target)| target.as_object())
                .fold(Bitboard::EMPTY, |all, object| all | met(object))
        } else if named == Objects::This {
            (self.subject.of.source).map_or(Bitboard::EMPTY, met)
        } else if named == Objects::Carried {
            s.of_each_carried(self.subject.info, met)
        } else {
            (self.objects(named)).fold(Bitboard::EMPTY, |all, slot| all | met(s.object_ref(slot)))
        };
        self.passing(
            creatures & s.permanents().slots(),
            Filter::Types(Types::CREATURE),
        )
    }
}
