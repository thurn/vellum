//! "That saddled it this turn".

use crate::render::Ctx;

impl Ctx {
    /// The words of [`crate::Filter::CrewedOrSaddledThisThisTurn`]: a permanent that asks is
    /// saddled (see CR 702.171c). Vehicles use [`crate::Filter::CrewedThisThisTurn`] instead.
    pub(super) fn mounted_this(&self) -> String {
        "that saddled it this turn".to_owned()
    }
}
