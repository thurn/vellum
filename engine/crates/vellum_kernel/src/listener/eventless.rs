//! Zone and shape validation for [`EventlessTrigger`]s that do not register in the listener table.
//!
//! Implements: none. Validates triggered abilities queued directly by the rules.

use vellum_card::{Filter, Players, Subject, Trigger, Zone, ZoneSet};

use super::Unmatched;
use super::classify::EventlessTrigger;

/// Validates an eventless trigger's zones and subject.
pub(super) fn check(
    eventless: EventlessTrigger,
    trigger: &Trigger,
    zones: ZoneSet,
) -> Result<(), Unmatched> {
    match eventless {
        // The draw itself offers each reveal, including miracle (see CR 702.94a).
        // Only the player who chose to reveal this draw triggers the linked ability.
        EventlessTrigger::RevealFirstDraw => {
            if zones != ZoneSet::BATTLEFIELD {
                return Err(Unmatched::Zone);
            }
            if !matches!(trigger.subject, Subject::A(_)) {
                return Err(Unmatched::Subject);
            }
            Ok(())
        }
        // The draw queues it (see CR 121.2), for the player and the name that a permanent chose.
        EventlessTrigger::DrawsChosenName => {
            if zones != ZoneSet::BATTLEFIELD {
                return Err(Unmatched::Zone);
            }
            if !matches!(trigger.subject, Subject::A(Filter::Any))
                || trigger.whose != Players::Chosen
            {
                return Err(Unmatched::Subject);
            }
            Ok(())
        }
        EventlessTrigger::Miracle if zones == ZoneSet::of(Zone::Hand) => Ok(()),
        // A spell's haunt trigger is queued once the resolving spell lands in a graveyard
        // (see CR 702.55a), so no listener table entry watches for it.
        EventlessTrigger::PutIntoGraveyardByResolving if zones == ZoneSet::of(Zone::Graveyard) => {
            Ok(())
        }
        EventlessTrigger::Miracle | EventlessTrigger::PutIntoGraveyardByResolving => {
            Err(Unmatched::Zone)
        }
        // A reflexive ability waits for no event: the instruction that names it makes it
        // trigger (see CR 603.12), so no object listens for it.
        // Nor does one that waits for what was exiled until a permanent leaves the battlefield:
        // the return makes it trigger (see CR 610.3).
        // Nor does what a player may pay for until a time: paying carries it out (see CR 116.2c).
        EventlessTrigger::Reflexive
        | EventlessTrigger::ReturnedByThis
        | EventlessTrigger::PaidAction => {
            if trigger.delayed {
                Ok(())
            } else {
                Err(Unmatched::Delayed)
            }
        }
        // A room ability waits for no event: venturing moves the venture marker into its room
        // and makes it trigger (see CR 309.4c), so no object listens for it.
        EventlessTrigger::Room => Ok(()),
        // Queued directly when the permanent's cumulative upkeep is paid, or isn't (see CR
        // 702.24a).
        EventlessTrigger::CumulativeUpkeep => {
            if zones != ZoneSet::BATTLEFIELD {
                return Err(Unmatched::Zone);
            }
            if !matches!(trigger.subject, Subject::This) {
                return Err(Unmatched::Subject);
            }
            Ok(())
        }
    }
}
