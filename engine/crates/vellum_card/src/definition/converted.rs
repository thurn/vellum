//! The back face of a transforming card that is cast converted, for the More Than Meets the Eye
//! cost its front face prints.

use super::Face;
use super::face::FaceUse;
use crate::cost::CastingOption;
use crate::mana::ManaCost;

impl Face {
    /// The More Than Meets the Eye cost for which this back face of a transforming card is cast,
    /// if its front prints one ([CR 702.162a]): "'More Than Meets the Eye [cost]' means 'You may
    /// cast this card converted by paying [cost] rather than its mana cost.'" Such a back face
    /// lists the same [`Face::casting`] as its front, as one cast with disturb does
    /// ([`Face::casts_disturbed`]), and its rendered text leaves the copy out.
    ///
    /// [CR 702.162a]: https://yawgatog.com/resources/magic-rules/#R702162a
    #[inline]
    pub const fn converted_cost(&self) -> Option<ManaCost> {
        if !matches!(self.use_of_face, FaceUse::TransformingBack) {
            return None;
        }
        let mut i = 0;
        while i < self.casting.len() {
            if let CastingOption::MoreThanMeetsTheEye(cost) = self.casting[i] {
                return Some(cost);
            }
            i += 1;
        }
        None
    }

    /// Whether this is a back face cast for a More Than Meets the Eye cost
    /// ([`Face::converted_cost`]), from any zone the card may be cast from.
    #[inline]
    pub const fn casts_converted(&self) -> bool {
        self.converted_cost().is_some()
    }

    /// Whether this back face lists casting options that its front face prints: disturb
    /// ([`Face::casts_disturbed`]) or More Than Meets the Eye ([`Face::casts_converted`]).
    pub const fn casts_turned(&self) -> bool {
        self.casts_disturbed() || self.casts_converted()
    }
}
