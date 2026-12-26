//! The parts of a granted ability's cost that act on the permanent that granted it.

use crate::cost::{CostAction, CostPart};

impl CostPart {
    /// "Exile [the permanent that granted this ability]" ([`CostPart::Granter`]).
    pub const fn exile_granter() -> CostPart {
        CostPart::Granter(CostAction::Exile)
    }

    /// "Tap [the permanent that granted this ability]" ([`CostPart::Granter`]).
    pub const fn tap_granter() -> CostPart {
        CostPart::Granter(CostAction::Tap)
    }

    /// "Sacrifice [the permanent that granted this ability]" ([`CostPart::Granter`]). Only the
    /// player who controls that permanent can pay it ([CR 701.21a]): "A player can’t sacrifice
    /// something that isn’t a permanent, or something that’s a permanent they don’t control."
    ///
    /// [CR 701.21a]: https://yawgatog.com/resources/magic-rules/#R70121a
    pub const fn sacrifice_granter() -> CostPart {
        CostPart::Granter(CostAction::Sacrifice)
    }

    /// "Unattach [the Equipment that granted this ability]" ([`CostPart::Granter`],
    /// [`CostAction::Unattach`]): Toralf's Hammer's.
    pub const fn unattach_granter() -> CostPart {
        CostPart::Granter(CostAction::Unattach)
    }
}
