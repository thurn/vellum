//! The face a spell is cast with and the costs it pays, in the two bytes that an option of a
//! decision has for them.

use std::hash::{Hash, Hasher};

use super::{Castings, KeyedGrants};
use crate::definition::FaceIx;

/// The face a card is cast with and what the cast pays, together in two bytes.
///
/// A decision holds up to 63 options and is copied on every engine step, and an option has two
/// bytes beside its tag and its slot. A [`FaceIx`] and a [`Castings`] take three, but a game has
/// few enough faces and added ways for four bits each:
///
/// - The first byte is the low byte of the [`Castings`]: the face's own options and the code of a
///   way no face lists.
/// - The second byte has the low four bits of the face, and above them the number of the added way
///   plus one, or 0 for none ([`Castings::with_added_way`]). The printed faces are 0 to 3 and the
///   face-down ones 245 to 255, so the low four bits tell them all apart.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct FaceCosts([u8; 2]);

// Every face-down face has the high four bits set, and low four bits that no printed face has.
const _: () = assert!(
    FaceIx::DOWN_NOTED_NAME.get() == FaceCosts::FACE_DOWN | FaceCosts::FIRST_FACE_DOWN
        && FaceIx::LOCKED.get() < FaceCosts::FIRST_FACE_DOWN
);

// The number of every added way, plus one, fits above the face.
const _: () = assert!(KeyedGrants::MOST_ADDED <= FaceCosts::LOW as usize);

impl FaceCosts {
    /// The bits of a face that the second byte keeps.
    const LOW: u8 = 0b1111;

    /// The bits that every face-down face has and that the second byte leaves out.
    const FACE_DOWN: u8 = !FaceCosts::LOW;

    /// The low four bits of the first face-down face. A lower number is a printed face.
    const FIRST_FACE_DOWN: u8 = 5;

    /// A cast with `face` that pays `costs`.
    ///
    /// # Panics
    ///
    /// If `face` is no face of any card.
    #[inline]
    pub const fn new(face: FaceIx, costs: Castings) -> FaceCosts {
        let index = face.get();
        assert!(
            index < FaceCosts::FIRST_FACE_DOWN || face.is_face_down(),
            "a printed or face-down face"
        );
        FaceCosts([costs.0, index & FaceCosts::LOW | costs.1 << 4])
    }

    /// The face the card is cast with.
    #[inline]
    pub const fn face(self) -> FaceIx {
        let low = self.0[1] & FaceCosts::LOW;
        FaceIx::of_index(if low < FaceCosts::FIRST_FACE_DOWN {
            low
        } else {
            low | FaceCosts::FACE_DOWN
        })
    }

    /// What the cast pays.
    #[inline]
    pub const fn costs(self) -> Castings {
        Castings(self.0[0], self.0[1] >> 4)
    }

    /// The face and what the cast pays.
    #[inline]
    pub const fn parts(self) -> (FaceIx, Castings) {
        (self.face(), self.costs())
    }
}

/// The face and then the costs, as an option hashed them when it held each on its own: the
/// benchmark corpora and saved games pin states by their hashes.
impl Hash for FaceCosts {
    fn hash<H: Hasher>(&self, h: &mut H) {
        self.parts().hash(h);
    }
}

impl std::fmt::Debug for FaceCosts {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("FaceCosts")
            .field("face", &self.face())
            .field("costs", &self.costs())
            .finish()
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    #[test]
    fn every_face_and_every_set_of_costs_comes_back_unchanged() {
        let faces = (0..=u8::MAX)
            .map(FaceIx::of_index)
            .filter(|face| face.get() <= FaceIx::LOCKED.get() || face.is_face_down());
        let ways = u8::try_from(KeyedGrants::MOST_ADDED).expect("a few ways");
        // Each low byte is a set of listed options with one of the 16 codes, cast with each added
        // way or none.
        let costs: Vec<Castings> = (0..=u8::MAX)
            .flat_map(|low| {
                let coded = Castings(low, 0);
                (0..ways)
                    .map(move |way| coded.with_added_way(way))
                    .chain([coded])
            })
            .collect();
        let mut packed = HashSet::new();
        let mut count = 0;
        for face in faces {
            for &costs in &costs {
                let both = FaceCosts::new(face, costs);
                assert_eq!(both.parts(), (face, costs));
                packed.insert(both.0);
                count += 1;
            }
        }
        assert_eq!(count, 15 * 256 * 16);
        assert_eq!(packed.len(), count, "no two casts are packed alike");
    }
}
