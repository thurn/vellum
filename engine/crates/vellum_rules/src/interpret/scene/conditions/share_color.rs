//! Whether objects have a card type or a color in common (`Condition::ShareCardType`,
//! `Condition::AllShareCardType`, `Condition::ShareColor`,
//! `Condition::SameColors`).
//!
//! Implements: none. Reads object colors through `State`.

use vellum_card::{Objects, Types};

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

    /// Whether there is a card type that every object `names` names has. It is
    /// true of no objects, since none of them lacks it.
    pub(super) fn all_share_card_type(&self, names: Objects) -> bool {
        let shared =
            self.objects(names)
                .one_per_stack()
                .fold(None, |shared: Option<Types>, slot| {
                    let types = self.s.types(self.t, slot);
                    Some(shared.map_or(types, |shared| shared.intersection(types)))
                });
        shared.is_none_or(|types| !types.is_empty())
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

    /// Whether there are two or more of the objects `names` names and all of them have exactly
    /// the same colors.
    pub(super) fn same_colors(&self, names: Objects) -> bool {
        let objects = self.objects(names);
        let colors = |slot| self.s.colors(self.t, slot);
        let several = objects.any(|slot| self.s.multiplicity(slot) > 1)
            || objects.any(|one| objects.any(|other| other != one));
        several && objects.all(|one| objects.all(|other| colors(one) == colors(other)))
    }
}
