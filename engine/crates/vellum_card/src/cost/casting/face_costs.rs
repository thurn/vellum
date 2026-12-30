//! The face a spell is cast with and the costs it pays, in the two bytes that an option of a
//! decision has for them.

use std::hash::{Hash, Hasher};

use super::Castings;
use crate::definition::FaceIx;

/// The face a card is cast with and what the cast pays, together in two bytes.
///
/// A decision holds up to 63 options and is copied on every engine step, and an option has two
/// bytes beside its tag and its slot. A [`FaceIx`] and a [`Castings`] take three, but they have
/// only 15 and 512 values between them that a cast can have:
///
/// - The first byte is the low byte of the [`Castings`]: the face's own options in the low four
///   bits, and in the high four the code of a way no face lists. For a cast that pays an added
///   way ([`Castings::with_added_way`]), which has no such code, the high four bits are the
///   number of the way.
/// - The second byte has the low four bits of the face, and [`FaceCosts::ADDED`] if the cast pays
///   an added way. The printed faces are 0 to 3 and the face-down ones 245 to 255, so the low
///   four bits tell them all apart.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct FaceCosts([u8; 2]);

// Every face-down face has the high four bits set, and low four bits that no printed face has.
const _: () = assert!(
    FaceIx::DOWN_NOTED_NAME.get() == FaceCosts::FACE_DOWN | FaceCosts::FIRST_FACE_DOWN
        && FaceIx::LOCKED.get() < FaceCosts::FIRST_FACE_DOWN
);

impl FaceCosts {
    /// The bit of the second byte that says the first holds the number of an added way.
    const ADDED: u8 = 1 << 4;

    /// The bits of a face that the second byte keeps, and of the options a face lists in the
    /// first.
    const LOW: u8 = 0b1111;

    /// The bits that every face-down face has and that the second byte leaves out.
    const FACE_DOWN: u8 = !FaceCosts::LOW;

    /// The low four bits of the first face-down face. A lower number is a printed face.
    const FIRST_FACE_DOWN: u8 = 5;

    /// A cast with `face` that pays `costs`.
    ///
    /// # Panics
    ///
    /// If `face` is no face of any card, or `costs` has both an added way and the code of
    /// another way that no face lists: there is no room for both, and dropping either would make
    /// the cast pay the wrong cost.
    #[inline]
    pub const fn new(face: FaceIx, costs: Castings) -> FaceCosts {
        let index = face.get();
        assert!(
            index < FaceCosts::FIRST_FACE_DOWN || face.is_face_down(),
            "a printed or face-down face"
        );
        let low = index & FaceCosts::LOW;
        match costs.added_way() {
            None => FaceCosts([costs.0, low]),
            Some(way) => {
                assert!(
                    costs.0 & Castings::UNLISTED == 0 && way <= FaceCosts::LOW,
                    "one way that no face lists at most"
                );
                FaceCosts([costs.0 | way << 4, low | FaceCosts::ADDED])
            }
        }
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
        let first = self.0[0];
        if self.0[1] & FaceCosts::ADDED == 0 {
            Castings(first, 0)
        } else {
            Castings(first & FaceCosts::LOW, (first >> 4) + 1)
        }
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
    use crate::cost::KeyedGrants;

    #[test]
    fn every_face_and_every_set_of_costs_comes_back_unchanged() {
        let faces = (0..=u8::MAX)
            .map(FaceIx::of_index)
            .filter(|face| face.get() <= FaceIx::LOCKED.get() || face.is_face_down());
        // Each low byte is a set of listed options with one of the 16 codes, no way among them.
        let coded = (0..=u8::MAX).map(|low| Castings(low, 0));
        let ways = u8::try_from(KeyedGrants::MOST_ADDED).expect("a few ways");
        let added = (0..ways).flat_map(|way| {
            (0..1 << Castings::MOST).map(move |listed| Castings(listed, 0).with_added_way(way))
        });
        let costs: Vec<Castings> = coded.chain(added).collect();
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
        assert_eq!(count, 15 * 512);
        assert_eq!(packed.len(), count, "no two casts are packed alike");
    }

    #[test]
    #[should_panic(expected = "one way that no face lists at most")]
    fn an_added_way_with_another_code_is_refused() {
        let _ = FaceCosts::new(FaceIx::FRONT, Castings::NONE.with_added_way(0).with_free());
    }
}
