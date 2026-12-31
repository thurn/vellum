//! Whether an object already has an ability that a card grants
//! ([`vellum_card::Condition::HasGranted`]).
//!
//! Implements: none. The layers module declares the rules of the abilities objects have.

use vellum_card::{GrantIx, Objects};

use crate::layout::Layout;
use crate::state::GrantRef;

use super::Scene;

impl<L: Layout> Scene<'_, L> {
    /// Whether there is such an object and each has the ability at `grant` of the face that asks, as
    /// the layers left it. The definition of the ability is what is compared, so it is the same
    /// ability whichever object of that card, or copy of one, granted it.
    #[cold]
    #[inline(never)]
    pub(super) fn has_granted(&self, names: Objects, grant: GrantIx) -> bool {
        let of = &self.subject.of;
        let asked = GrantRef::<L>::on_face(self.t, of.card, of.face, grant).ability(self.t);
        let objects = self.objects(names);
        !objects.is_empty()
            && objects.all(|slot| {
                (self.s.abilities(self.t, slot)).any(|(_, ability)| std::ptr::eq(ability, asked))
            })
    }
}
