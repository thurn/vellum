//! Which face of a permanent a checkpoint records as up ([`super::Permanent::face`]).

use serde::{Deserialize, Serialize};
use vellum_engine::card::FaceIx;

/// Which face of a permanent is up.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Face {
    #[default]
    Front,
    /// The back face of a double-faced card
    /// ([CR 712.2](https://yawgatog.com/resources/magic-rules/#R7122)), or the prototyped
    /// characteristics of a prototype card, which the definition holds in the same place
    /// ([`FaceIx::PROTOTYPE`]).
    Back,
    /// Face down, a 2/2 with no name or text
    /// ([CR 708.2](https://yawgatog.com/resources/magic-rules/#R7082)).
    Down,
    /// Face down with ward {2}, as a cloaked or disguised permanent is
    /// ([CR 701.58a](https://yawgatog.com/resources/magic-rules/#R70158a)).
    DownWard,
    /// Face down as a 5/5 artifact creature ([`FaceIx::DOWN_ARTIFACT_5_5`]).
    DownArtifact,
    /// A Room with both doors unlocked. One with only its left or right door unlocked has
    /// `Front` or `Back` up ([CR 709.5](https://yawgatog.com/resources/magic-rules/#R7095)).
    BothDoors,
    /// A Room with neither door unlocked.
    Locked,
}

impl Face {
    pub(super) fn of(face: FaceIx) -> Face {
        match face {
            FaceIx::FRONT => Face::Front,
            FaceIx::BACK => Face::Back,
            FaceIx::DOWN => Face::Down,
            FaceIx::DOWN_WARD => Face::DownWard,
            FaceIx::DOWN_ARTIFACT_5_5 => Face::DownArtifact,
            FaceIx::FUSED => Face::BothDoors,
            FaceIx::LOCKED => Face::Locked,
            face => unreachable!("no face {}", face.get()),
        }
    }

    pub(super) fn ix(self) -> FaceIx {
        match self {
            Face::Front => FaceIx::FRONT,
            Face::Back => FaceIx::BACK,
            Face::Down => FaceIx::DOWN,
            Face::DownWard => FaceIx::DOWN_WARD,
            Face::DownArtifact => FaceIx::DOWN_ARTIFACT_5_5,
            Face::BothDoors => FaceIx::FUSED,
            Face::Locked => FaceIx::LOCKED,
        }
    }
}
