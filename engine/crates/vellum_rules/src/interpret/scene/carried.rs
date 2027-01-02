//! The objects a delayed triggered ability carried, as its effect names them.
//!
//! Implements: none. Reads what the parent module's rules carried.

use vellum_card::{CarriedPart, Objects};

use super::Scene;
use crate::bitboard::Bitboard;
use crate::layout::Layout;
use crate::query::Copiable;
use crate::state::{ObjectRef, Zone};

impl<L: Layout> Scene<'_, L> {
    /// "That Archer": the source of the damage the ability triggered on, whether it is still where
    /// it was or has left ([`State::carried_dealer`](crate::state::State::carried_dealer)).
    #[cold]
    #[inline(never)]
    pub(super) fn dealer(&self) -> Option<ObjectRef<L>> {
        let info = self.subject.info;
        crate::stack::trigger::ability(self.t, &self.subject.of)
            .names_triggered_dealer()
            .then(|| self.s.carried_dealer(info))
            .flatten()
    }

    /// What each permanent a "one or more permanents enter" ability triggered on was as it left
    /// the battlefield or phased out, for those that have, its X, and how many tokens it was
    /// ([`State::departed_entrants`](crate::state::State::departed_entrants)).
    pub(crate) fn departed_entrants(&self) -> impl Iterator<Item = (Copiable<L>, L::Count, u64)> {
        (self.s.departed_entrants(self.subject.info)).map(|(row, x, n)| (row.copiable, x, n))
    }

    /// The objects a delayed ability carried that still have the same incarnation.
    /// See CR 603.7c: "if that object is no longer in the zone it's expected to be in at
    /// the time the delayed triggered ability resolves, the ability won't affect it."
    /// The cards a merged or melded permanent became in exile are found together
    /// (see CR 713.8c). A permanent that has phased out keeps its incarnation, but the ability
    /// can't affect it (see CR 702.26b).
    #[cold]
    #[inline(never)]
    pub(super) fn carried_objects(&self, only_yours: bool) -> Bitboard<L::Slot> {
        let s = self.s;
        let info = self.subject.info;
        let trigger = crate::stack::trigger::ability(self.t, &self.subject.of).trigger();
        let carried = if trigger.is_some_and(vellum_card::Trigger::reads_targets_of_a_cast) {
            crate::stack::trigger::spell_targets::named(s, info)
        } else if info.carries_group() {
            let group = s.carried_group(info);
            // What "one or more ... are put into exile" triggered on is found in exile alone
            // (see CR 400.7e): a commander's card, parted from the permanent that was exiled,
            // may have gone to the command zone (see CR 903.9c).
            if trigger.is_some_and(vellum_card::Trigger::is_batched_exile) {
                group & s.in_zone(Zone::Exile)
            } else if trigger.is_some_and(vellum_card::Trigger::is_batched_dies) {
                // What "one or more ... die" triggered on is found in a graveyard alone (see
                // CR 400.7e): a commander or a card removed before resolution is no longer there.
                group & s.in_zone(Zone::Graveyard)
            } else {
                group
            }
        } else {
            self.triggered_on()
                .map_or(Bitboard::EMPTY, |object| s.exiled_together(object.slot))
        };
        let carried = carried & !s.phased_out();
        if only_yours {
            carried.filter(|slot| {
                matches!(s.object(slot).zone(), Zone::Battlefield | Zone::Stack)
                    && s.controller_or_owner(slot) == Some(self.you())
            })
        } else {
            carried
        }
    }

    /// The permanents a delayed ability carried that are phased out now, for an instruction that
    /// phases them in ([`vellum_card::KeywordEffect::PhaseIn`]). A permanent keeps its incarnation as
    /// it phases out, so one that left the battlefield since is not among them.
    #[cold]
    #[inline(never)]
    pub(crate) fn carried_phased_out(&self) -> Bitboard<L::Slot> {
        let (s, info) = (self.s, self.subject.info);
        let carried = if info.carries_group() {
            s.carried_group(info)
        } else {
            (info.object.filter(|&object| s.is_current(object)))
                .map_or(Bitboard::EMPTY, |object| Bitboard::single(object.slot))
        };
        carried & s.phased_out()
    }

    /// The object a delayed ability names apart from the others it carries, or those others
    /// ([`Objects::CarriedPart`]), each only while it has the same incarnation, as
    /// [`Scene::carried_objects`] says.
    #[cold]
    #[inline(never)]
    pub(super) fn carried_part(&self, part: CarriedPart) -> Bitboard<L::Slot> {
        let first = self.s.first_carried(self.subject.info) & !self.s.phased_out();
        match part {
            CarriedPart::First => first,
            CarriedPart::Others => self.carried_objects(false) & !first,
        }
    }

    /// The one card in exile that `objects` names: as it is, or as what the permanent it named became
    /// when an instruction of this effect exiled it (see CR 400.7j).
    #[cold]
    #[inline(never)]
    pub(crate) fn exiled_as(&self, objects: Objects) -> Option<L::Slot> {
        let named = match self.departed_permanent(objects) {
            Some(left) => self.found_slot_in(left, Zone::Exile),
            None => self.objects(objects) & self.s.in_zone(Zone::Exile),
        };
        self.s.each_token(named).sole()
    }
}
