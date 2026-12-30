//! The parts of an Aura's cost that act on the permanent it enchants.

use crate::cost::{Chosen, CostAction, CostPart, Measure};
use crate::effect::Objects;
use crate::filter::Filter;
use crate::ids::Zone;

impl CostPart {
    /// "Sacrifice enchanted creature": the permanent the source is attached to, which only the
    /// player who controls it can sacrifice ([CR 701.21a]): "A player can’t sacrifice something
    /// that isn’t a permanent, or something that’s a permanent they don’t control." The effect
    /// reads it as [`Objects::Paid`] of [`CostAction::Sacrifice`].
    ///
    /// [CR 701.21a]: https://yawgatog.com/resources/magic-rules/#R70121a
    pub const SACRIFICE_ENCHANTED: CostPart = CostPart::Chosen(
        CostAction::Sacrifice,
        Chosen {
            zone: Zone::Battlefield,
            filter: Filter::OneOf(&Objects::AttachedTo),
            other: false,
            measure: Measure::Count(1),
        },
    );
}

impl Chosen {
    /// Whether these are the permanent the source of the cost is attached to
    /// ([`CostPart::SACRIFICE_ENCHANTED`]), which the reader of the cost finds by the attachment.
    pub const fn is_host(&self) -> bool {
        matches!(self.filter, Filter::OneOf(Objects::AttachedTo))
    }
}
