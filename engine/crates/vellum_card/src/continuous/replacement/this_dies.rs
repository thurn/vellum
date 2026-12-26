//! A permanent replacing its own death ([`Replaced::ThisDies`]), or that of others
//! ([`Replaced::Dies`]).

use super::{Replaced, Replacement, Rewrite};
use crate::filter::Filter;
use crate::ids::Zone;

impl Replacement {
    /// "If this creature would die, exile it instead" ([CR 614.1a], [CR 700.4]): replaces only
    /// being put into a graveyard from the battlefield, not being milled or discarded.
    ///
    /// [CR 614.1a]: https://yawgatog.com/resources/magic-rules/#R6141a
    /// [CR 700.4]: https://yawgatog.com/resources/magic-rules/#R7004
    pub const THIS_DIES_EXILED: Replacement = Replacement::this_dies_to(Zone::Exile);

    /// "If this permanent would die, put it into [instead] instead" ([CR 614.1a], [CR 700.4]):
    /// replaces only being put into a graveyard from the battlefield, not being milled or
    /// discarded.
    ///
    /// [CR 614.1a]: https://yawgatog.com/resources/magic-rules/#R6141a
    /// [CR 700.4]: https://yawgatog.com/resources/magic-rules/#R7004
    pub const fn this_dies_to(instead: Zone) -> Replacement {
        Replacement {
            replaces: Replaced::ThisDies,
            rewrite: Rewrite::ToZone(instead),
        }
    }

    /// "If [a permanent the filter accepts] would die, put it into [instead] instead": "If a
    /// creature dealt damage by this creature this turn would die, exile it instead", whose filter
    /// names [`Filter::DealtDamageByThisThisTurn`]. Incendiary Oracle ([CR 614.1a], see
    /// [CR 700.4]).
    ///
    /// [CR 614.1a]: https://yawgatog.com/resources/magic-rules/#R6141a
    /// [CR 700.4]: https://yawgatog.com/resources/magic-rules/#R7004
    pub const fn dies_to(objects: &'static Filter, instead: Zone) -> Replacement {
        Replacement {
            replaces: Replaced::Dies(objects),
            rewrite: Rewrite::ToZone(instead),
        }
    }
}
