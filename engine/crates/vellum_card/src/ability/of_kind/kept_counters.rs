//! Counters that stay on an object as it changes zones.

use crate::ability::{Ability, AbilityKind};
use crate::ids::ZoneSet;

use super::OfKind;

impl Ability {
    /// "Counters remain on this creature as it moves to any zone other than [`zones`]": keep
    /// counters when changing zones except to the listed destinations. It changes what [CR 122.2]
    /// says: "Counters on an object are not retained if that object moves from one zone to another."
    /// Every kind of counter stays, whatever put it there. The counters are not put on the object
    /// again, so nothing that changes how many counters are put, or triggers on that, applies. The
    /// object is still a new one in the zone it moves to (see CR 400.7), with nothing attached to it.
    ///
    /// The ability works in every zone, and the object must have it in the zone it is moving from.
    /// So a permanent that became a copy of such a card keeps its counters as it leaves the
    /// battlefield, and loses them the next time it moves. Me, the Immortal.
    ///
    /// [CR 122.2]: https://yawgatog.com/resources/magic-rules/#R1222
    pub const fn retain_counters_except(zones: ZoneSet) -> Ability {
        Ability {
            of_kind: OfKind::KeepsCounters(zones),
            zones: ZoneSet::ALL,
            ..Ability::of(AbilityKind::Static)
        }
    }

    /// The zones to which this object's counters do not go with it, if its counters otherwise stay
    /// on it as it changes zones ([`Ability::retain_counters_except`]).
    pub const fn loses_counters_in(&self) -> Option<ZoneSet> {
        if let OfKind::KeepsCounters(zones) = self.of_kind {
            Some(zones)
        } else {
            None
        }
    }
}
