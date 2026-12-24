//! A face's picture made from its scan.

use kit_base::atlas::FaceSize;

use crate::encode::decode;
use crate::faces::{MatchFace, RoomFace};
use crate::frame::{
    cost_over, door_over, inset_over, mode_over, plate_over, stats_over, title_over, type_line_over,
};

/// The face's pixels from its scan's bytes: the scan scaled to the face's size, with what the
/// game changed drawn over it. That is the current cost, the current type line, the frame in
/// place of a noncreature's power and toughness, a modal spell's chosen mode, and an ability's
/// plate (whose English text stays English over a localized scan) and title. Each function
/// leaves a face it does not concern as it is. A scan is never replaced by a drawn card.
pub(super) fn from_scan(bytes: &[u8], face: &MatchFace, size: FaceSize) -> Option<Vec<u8>> {
    let pixels = if matches!(face.room, Some(RoomFace::Half { .. })) {
        door_over(&decode(bytes, FaceSize::Full).ok()?, face, size)
    } else {
        inset_over(decode(bytes, size).ok()?, face, size)
    };
    let pixels = stats_over(cost_over(pixels, face, size), face, size);
    let pixels = type_line_over(pixels, face, size);
    let pixels = mode_over(pixels, face, size);
    Some(title_over(plate_over(pixels, face, size), face, size))
}
