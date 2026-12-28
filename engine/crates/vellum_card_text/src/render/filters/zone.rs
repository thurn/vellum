//! The zone a filter names its objects in, which decides whether a noun phrase reads as a
//! permanent, a spell or a card in a zone.

use crate::filter::Filter;
use crate::ids::Zone;
use crate::render::words::{with_article, zone_name};

/// Where a spell was cast from when nobody in particular has the zone: "a graveyard", "exile".
pub(super) fn cast_from_place(zone: Zone) -> String {
    if zone == Zone::Exile {
        zone_name(zone).to_owned()
    } else {
        with_article(zone_name(zone))
    }
}

/// Whether `filter` restricts its matches to the stack (`Filter::InZone(Zone::Stack)`), directly
/// or inside a conjunction.
pub(super) fn in_stack(filter: Filter) -> bool {
    zone_of(filter) == Some(Zone::Stack)
}

/// The zone `filter` names its objects in ([`Filter::InZone`]), itself or in a conjunction.
pub(in crate::render) fn zone_of(filter: Filter) -> Option<Zone> {
    if let Filter::InZone(zone) = filter {
        Some(zone)
    } else if let Filter::All(filters) = filter {
        filters.iter().find_map(|&f| zone_of(f))
    } else {
        None
    }
}
