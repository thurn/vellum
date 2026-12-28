//! The number that the creature a station cost tapped stations with, where it is not its power.
//!
//! Implements: none. Reads what `continuous::rule_change::stations` finds (see CR 702.184c).

use vellum_card::Objects;
use vellum_kernel::Number as _;

use super::Scene;
use crate::continuous::rule_change::{StationsBy, stations_by};
use crate::layout::Layout;
use crate::state::Derived;

impl<L: Layout> Scene<'_, L> {
    /// Whether the creature the cost of this station ability tapped stations with another number
    /// than its power.
    pub(super) fn stations_otherwise(&self) -> bool {
        self.stations_by() != StationsBy::Power
    }

    /// What the creature that the cost of this station ability tapped stations with
    /// ([`stations_by`]). Enlist reads the creature its cost tapped too, and no rule changes that.
    fn stations_by(&self) -> StationsBy {
        let onto = || self.objects(Objects::This).sole();
        (self.paid_object())
            .map(|creature| stations_by(self.s, self.t, creature, &onto))
            .filter(|&by| by != StationsBy::Power && self.is_station())
            .unwrap_or(StationsBy::Power)
    }

    /// The number that creature stations with, as it is or last was (see CR 608.2h).
    #[cold]
    #[inline(never)]
    pub(super) fn stationed(&self) -> i64 {
        let of = |known: &Derived<L>| {
            let (power, toughness) = (known.power.to_i64(), known.toughness.to_i64());
            self.stations_by().number(power, toughness)
        };
        match self.paid_object() {
            Some(creature) if self.s.is_current(creature) => of(self.s.derived(creature.slot)),
            _ => self.departed_paid(|row| of(&row.derived)),
        }
    }

    #[allow(
        clippy::disallowed_methods,
        reason = "reads the resolving ability from the face that prints it"
    )]
    fn is_station(&self) -> bool {
        let of = &self.subject.of;
        of.ability
            .of_face(self.t.def(of.card).face(of.face))
            .is_station()
    }
}
