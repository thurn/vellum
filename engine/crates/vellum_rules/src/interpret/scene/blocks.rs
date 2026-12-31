//! The creatures that others blocked, or were in a block with, before now.
//!
//! Implements: none. Resolves references for the instructions that name them.

use vellum_card::{Filter, Objects, Types};

use super::Scene;
use crate::PlayerSet;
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
            (self.objects(named))
                .one_per_stack()
                .fold(Bitboard::EMPTY, |all, slot| all | met(s.object_ref(slot)))
        };
        self.passing(
            creatures & s.permanents().slots(),
            Filter::Types(Types::CREATURE),
        )
    }

    /// The players who controlled the creatures `attacker` names when `blocker` last blocked each
    /// this turn ([`vellum_card::Players::ControllerWhenBlockedBy`]). An attacker is found though it
    /// has left the battlefield, by the slot it was in.
    #[cold]
    #[inline(never)]
    pub(super) fn controllers_when_blocked(
        &self,
        attacker: Objects,
        blocker: Objects,
    ) -> PlayerSet {
        let mut who = PlayerSet::NOBODY;
        for blocker in self.objects(blocker).one_per_stack().sorted(|slot| slot) {
            let blocker = self.s.object_ref(blocker);
            for attacker in self.objects(attacker).one_per_stack().sorted(|slot| slot) {
                if let Some(player) = self.s.controller_when_blocked(attacker, blocker)
                    && self.s.players().contains(player)
                {
                    who.insert(player);
                }
            }
        }
        who
    }

    /// The other members of the declared bands of the creatures `named` names (see CR 702.22e). A
    /// band lasts for the rest of combat, and a creature removed from combat is in no band (see
    /// CR 702.22f).
    #[cold]
    #[inline(never)]
    pub(super) fn banded_with(&self, named: Objects) -> Bitboard<L::Slot> {
        let s = self.s;
        let named = self.objects(named);
        let bands = |slot| s.combat_band(slot);
        let others = (s.band_members())
            .filter(|&(member, band)| named.any(|slot| slot != member && bands(slot) == Some(band)))
            .map(|(member, _)| member)
            .collect::<Bitboard<L::Slot>>();
        others & s.permanents().slots()
    }
}
