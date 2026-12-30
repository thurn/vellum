//! The definition that a face-down permanent's record names, and what its listed abilities listen to
//! and replace.
//!
//! Implements: none. Finds the table's cards for the faces of face-down permanents.

use vellum_card::FaceIx;

use super::Copiable;
use crate::event::{Listens, Replaces};
use crate::layout::Layout;
use crate::table::GameTable;

impl<L: Layout> Copiable<L> {
    /// The card a face-down permanent's record names, out of line: most games have none.
    #[cold]
    #[inline(never)]
    pub(super) fn face_down_record(t: &GameTable, face: FaceIx) -> L::Card {
        if face == FaceIx::DOWN_WARD {
            t.face_down_ward::<L>()
        } else if face == FaceIx::DOWN_ARTIFACT_5_5 {
            t.face_down_artifact::<L>()
        } else if let Some(index) = face.down_land_index() {
            t.face_down_land::<L>(index)
        } else if let Some(index) = face.down_typed_index() {
            t.face_down_typed::<L>(index)
        } else if let Some(index) = face.down_spec_index() {
            t.face_down_spec::<L>(index)
        } else {
            t.face_down_copy::<L>()
        }
    }

    /// What a face-down permanent listens to, out of line: a cloaked or disguised one's ward
    /// ([`vellum_card::FACE_DOWN_WARD`]) and the triggered abilities that an effect listed for it
    /// ([`vellum_card::FACE_DOWN_SPECS`]), in the table's card for that face.
    #[cold]
    #[inline(never)]
    pub(super) fn face_down_listens(t: &GameTable, face: FaceIx) -> Listens {
        if face == FaceIx::DOWN_WARD || face.down_spec_index().is_some() {
            t.listens(Self::face_down_record(t, face))
        } else {
            Listens::NONE
        }
    }

    /// The kinds of event that the abilities an effect listed for a face-down permanent replace
    /// ([`vellum_card::FACE_DOWN_SPECS`]), out of line. No other face-down permanent has a
    /// replacement ability.
    #[cold]
    #[inline(never)]
    pub(super) fn face_down_replaces(t: &GameTable, face: FaceIx) -> Replaces {
        if face.down_spec_index().is_some() {
            t.replaces(Self::face_down_record(t, face))
        } else {
            Replaces::NONE
        }
    }
}
