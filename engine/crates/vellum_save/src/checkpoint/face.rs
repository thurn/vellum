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
    /// Face down as a 2/2 Cyberman artifact creature ([`FaceIx::DOWN_CYBERMAN`]).
    DownCyberman,
    /// Face down as a 2/2 Horror creature ([`FaceIx::DOWN_HORROR`]).
    DownHorror,
    /// Face down as a 3/3 with a noted name ([`FaceIx::DOWN_NOTED_NAME`]).
    DownNotedName,
    /// Face down as a Plains land ([`FaceIx::DOWN_PLAINS`]).
    DownPlains,
    /// Face down as an Island land ([`FaceIx::DOWN_ISLAND`]).
    DownIsland,
    /// Face down as a Swamp land ([`FaceIx::DOWN_SWAMP`]).
    DownSwamp,
    /// Face down as a Mountain land ([`FaceIx::DOWN_MOUNTAIN`]).
    DownMountain,
    /// Face down as a Forest land ([`FaceIx::DOWN_FOREST`]).
    DownForest,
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
            FaceIx::DOWN_CYBERMAN => Face::DownCyberman,
            FaceIx::DOWN_HORROR => Face::DownHorror,
            FaceIx::DOWN_NOTED_NAME => Face::DownNotedName,
            FaceIx::DOWN_PLAINS => Face::DownPlains,
            FaceIx::DOWN_ISLAND => Face::DownIsland,
            FaceIx::DOWN_SWAMP => Face::DownSwamp,
            FaceIx::DOWN_MOUNTAIN => Face::DownMountain,
            FaceIx::DOWN_FOREST => Face::DownForest,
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
            Face::DownCyberman => FaceIx::DOWN_CYBERMAN,
            Face::DownHorror => FaceIx::DOWN_HORROR,
            Face::DownNotedName => FaceIx::DOWN_NOTED_NAME,
            Face::DownPlains => FaceIx::DOWN_PLAINS,
            Face::DownIsland => FaceIx::DOWN_ISLAND,
            Face::DownSwamp => FaceIx::DOWN_SWAMP,
            Face::DownMountain => FaceIx::DOWN_MOUNTAIN,
            Face::DownForest => FaceIx::DOWN_FOREST,
            Face::BothDoors => FaceIx::FUSED,
            Face::Locked => FaceIx::LOCKED,
        }
    }
}
