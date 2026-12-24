//! What a Room on the battlefield shows of its two doors.

use serde::{Deserialize, Serialize};

/// The doors of a Room on the battlefield ([CR 709.5j]): "A door is a half of that permanent."
/// A permanent is a Room exactly when it has them, and with both locked it has no name of its
/// own, so its card is found by the names here.
///
/// [CR 709.5j]: https://yawgatog.com/resources/magic-rules/#R7095j
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DoorsView {
    pub left: Door,
    pub right: Door,
}

/// One door of a Room.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Door {
    /// The name printed on its half, whether it is locked or not.
    pub name: String,
    /// It has its unlocked designation, so the permanent has the half's name, mana cost and
    /// rules text.
    pub unlocked: bool,
}

/// Which door of a Room.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum DoorSide {
    Left,
    Right,
}

impl From<vellum_card::Door> for DoorSide {
    fn from(door: vellum_card::Door) -> Self {
        match door {
            vellum_card::Door::Left => Self::Left,
            vellum_card::Door::Right => Self::Right,
        }
    }
}

impl DoorsView {
    /// The door on the side `side`.
    #[must_use]
    pub const fn door(&self, side: DoorSide) -> &Door {
        match side {
            DoorSide::Left => &self.left,
            DoorSide::Right => &self.right,
        }
    }

    /// The door on the side `side`, to change.
    pub const fn door_mut(&mut self, side: DoorSide) -> &mut Door {
        match side {
            DoorSide::Left => &mut self.left,
            DoorSide::Right => &mut self.right,
        }
    }

    /// The name the rules give the Room: its unlocked door's, both of them, or none.
    #[must_use]
    pub fn name(&self) -> Option<String> {
        match (self.left.unlocked, self.right.unlocked) {
            (true, true) => Some(format!("{} // {}", self.left.name, self.right.name)),
            (true, false) => Some(self.left.name.clone()),
            (false, true) => Some(self.right.name.clone()),
            (false, false) => None,
        }
    }
}
