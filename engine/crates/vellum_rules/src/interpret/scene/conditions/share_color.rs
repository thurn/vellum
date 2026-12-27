//! Whether two objects share a color (`Condition::ShareColor`).
//!
//! Implements: none. Reads object colors through `State`.

use vellum_card::Objects;

use crate::layout::Layout;

use super::Scene;

impl<L: Layout> Scene<'_, L> {
    /// Whether two of the objects `names` names have a card type in common. Each token of a
    /// stack is an object like the others.
    pub(super) fn share_card_type(&self, names: Objects) -> bool {
        let objects = self.objects(names);
        let types = |slot| self.s.types(self.t, slot);
        objects.any(|slot| self.s.multiplicity(slot) > 1)
            || objects
                .any(|one| objects.any(|other| other != one && types(one).intersects(types(other))))
    }

    /// Whether two of the objects `names` names have a color in common. Each token of a
    /// stack is an object like the others.
    pub(super) fn share_color(&self, names: Objects) -> bool {
        let objects = self.objects(names);
        let colors = |slot| self.s.colors(self.t, slot);
        objects.any(|slot| self.s.multiplicity(slot) > 1 && !colors(slot).is_empty())
            || objects.any(|one| {
                objects.any(|other| other != one && colors(one).intersects(colors(other)))
            })
    }
}
