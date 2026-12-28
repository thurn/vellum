//! "You may cast this card from your graveyard, but not from anywhere else."

use super::Face;
use crate::Zone;

impl Face {
    /// "..., but not from anywhere else": the card can't be cast from any zone but `zone`,
    /// whatever effect would allow it there. It gives no permission itself: the face also lists
    /// [`crate::Ability::cast_self_from`] of the same zone, which the load check requires.
    #[must_use]
    pub const fn cast_only_from(self, zone: Zone) -> Face {
        Face {
            cast_only_from: Some(zone),
            ..self
        }
    }
}
