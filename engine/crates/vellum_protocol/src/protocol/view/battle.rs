//! What the table reads of a battle: whether an object is one, its protector, and so whose
//! side of the table it lies on.

use super::{CardType, DesignationView, ObjectView, Side};

impl ObjectView {
    /// Whether it is a battle.
    #[must_use]
    pub fn is_battle(&self) -> bool {
        self.types.contains(&CardType::Battle)
    }

    /// A battle's protector, when the view names one.
    #[must_use]
    pub fn protector(&self) -> Option<Side> {
        self.designations
            .iter()
            .find_map(|designation| match designation {
                DesignationView::Protector { side } => Some(*side),
                _ => None,
            })
    }

    /// Whose side of the table a permanent lies on: its controller's, except a battle with a
    /// protector, which lies among its protector's permanents. MTG Arena lays a Siege its
    /// caster controls at the right end of the opponent's back row, with the opponent's
    /// noncreature permanents (`2VW6ZzmS8U4` 24:21.0, 33:47.0), because the protector is the
    /// player who defends it.
    #[must_use]
    pub fn table_side(&self) -> Side {
        match self.protector() {
            Some(side) if self.is_battle() => side,
            _ => self.controller,
        }
    }
}
