//! An activation as the protocol names it.

use vellum_engine::card::ObjectAbility;
use vellum_engine::ids::SlotId;

use super::{Candidate, ObjectId};

/// Activating ability `ability` of the object in `slot`.
pub(in crate::protocol) fn activate<S: SlotId>(slot: S, ability: ObjectAbility) -> Candidate {
    let (ability, granted, merged) = match ability {
        ObjectAbility::Own(i) => (i.get(), false, None),
        // Only a card that is no permanent has the second kind, and nothing else grants it an
        // ability.
        ObjectAbility::Granted(k) | ObjectAbility::CardGrant(k) => (k, true, None),
        ObjectAbility::Merged(place, i) => (i.get(), false, Some(place)),
        ObjectAbility::Lent(row, k) => (k, true, Some(row)),
    };
    Candidate::Activate {
        slot: ObjectId::of(slot),
        ability,
        granted,
        merged,
    }
}
