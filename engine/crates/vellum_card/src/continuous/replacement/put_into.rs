//! An object going to another zone than the one it would be put into ([`Replaced::PutInto`],
//! [`Replaced::PutIntoNotCycled`]).

use super::{Replaced, Replacement, Rewrite};
use crate::counter::CounterKind;
use crate::filter::Filter;
use crate::ids::Zone;

impl Replacement {
    /// "If [objects] would be put into [zone] from anywhere, put it into [instead] instead":
    /// "If a card or token would be put into a graveyard from anywhere, exile it instead."
    pub const fn put_into(objects: &'static Filter, zone: Zone, instead: Zone) -> Replacement {
        Replacement {
            replaces: Replaced::PutInto(objects, zone),
            rewrite: Rewrite::ToZone(instead),
        }
    }

    /// "If [objects] would be put into [zone] from anywhere, instead that card is revealed and put
    /// on the bottom of that player's library" ([`Rewrite::RevealAndPutOnBottom`]). Wheel of Sun
    /// and Moon.
    pub const fn put_on_bottom(objects: &'static Filter, zone: Zone) -> Replacement {
        Replacement {
            replaces: Replaced::PutInto(objects, zone),
            rewrite: Rewrite::RevealAndPutOnBottom,
        }
    }

    /// Redirects a move and puts one counter on the object in its new zone.
    pub const fn put_into_with_counter(
        objects: &'static Filter,
        zone: Zone,
        instead: Zone,
        kind: CounterKind,
    ) -> Replacement {
        Replacement {
            replaces: Replaced::PutInto(objects, zone),
            rewrite: Rewrite::ToZoneWithCounter(instead, kind),
        }
    }

    /// "If [objects] would be put into [zone] from anywhere and it wasn't cycled, put it into
    /// [instead] instead": "If a card that has a cycling ability would be put into your graveyard
    /// from anywhere and it wasn't cycled, exile it instead." Only the discard that pays for the
    /// card's own cycling or typecycling ability is left alone ([CR 702.29c], see [CR 702.29f]). A
    /// later move of the same card, or its discard for anything else, is replaced.
    ///
    /// [CR 702.29c]: https://yawgatog.com/resources/magic-rules/#R70229c
    /// [CR 702.29f]: https://yawgatog.com/resources/magic-rules/#R70229f
    pub const fn put_into_not_cycled(
        objects: &'static Filter,
        zone: Zone,
        instead: Zone,
    ) -> Replacement {
        Replacement {
            replaces: Replaced::PutIntoNotCycled(objects, zone),
            rewrite: Rewrite::ToZone(instead),
        }
    }
}
