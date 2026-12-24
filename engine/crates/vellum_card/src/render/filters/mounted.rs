//! "That saddled it this turn" and "that crewed it this turn".

use crate::characteristics::Subtype;
use crate::render::Ctx;
use crate::words::Words;

impl Ctx {
    /// The words of [`crate::Filter::CrewedOrSaddledThisThisTurn`]: a Vehicle is crewed (see
    /// CR 702.122b), and any other permanent that asks is saddled (see CR 702.171c).
    pub(super) fn mounted_this(&self) -> String {
        let vehicle = (self.face)
            .is_some_and(|face| face.subtypes.read(&Words::NONE).contains(Subtype::Vehicle));
        let did = if vehicle { "crewed" } else { "saddled" };
        format!("that {did} it this turn")
    }
}
