//! Whether an object has toxic ([`Filter::WithToxic`](vellum_card::Filter::WithToxic)), and the
//! total toxic value of one ([`Amount::TotalToxic`](vellum_card::Amount::TotalToxic)).
//!
//! Implements: none. Finds the toxic abilities among those an object has (see CR 702.164b).

use vellum_card::{AbilityIx, Face};

use crate::layout::Layout;
use crate::object::{AbilityMask, Derived};
use crate::query::Copiable;
use crate::state::{LastKnown, State};
use crate::table::GameTable;

/// Whether `face` prints a toxic ability.
pub fn prints_toxic(face: &Face) -> bool {
    face.abilities.iter().any(|a| a.toxic_value().is_some())
}

/// Whether a permanent with the copiable values `copiable` still has a toxic ability of its own,
/// one of its face, of a card merged under it or one that a copy exception gave it, once it has
/// lost the abilities in `lost`. One that a copy exception gave is among the copiable values (see
/// [CR 707.9a]): "This ability becomes part of the copiable values for the copy, along with any
/// other abilities that were copied."
///
/// [CR 707.9a]: https://yawgatog.com/resources/magic-rules/#R7079a
fn keeps_its_own<L: Layout>(copiable: Copiable<L>, t: &GameTable, lost: L::AbilityMask) -> bool {
    if lost == L::AbilityMask::ALL {
        return false;
    }
    (0u8..)
        .zip(copiable.face(t).abilities)
        .any(|(n, a)| a.toxic_value().is_some() && !lost.contains(AbilityIx::new(n)))
        || copiable
            .merged_faces(t)
            .any(|(card, face)| prints_toxic(t.def(card).face(face)))
        || copiable.given_abilities(t).any(|(card, face, grant)| {
            let given = &t.def(card).face(face).grants[grant.index()];
            given.toxic_value().is_some()
        })
}

impl<L: Layout> State<L> {
    /// The total toxic value of the object in `slot` (see CR 702.164b): the sum of the N of each
    /// toxic ability it has now, its own and those effects gave it. Zero without toxic.
    #[cold]
    #[inline(never)]
    pub fn total_toxic(&self, t: &GameTable, slot: L::Slot) -> u64 {
        self.abilities(t, slot)
            .filter_map(|(_, a)| a.toxic_value())
            .map(u64::from)
            .sum()
    }

    /// Whether the object in `slot` has toxic now. A card exiled face down has none (see
    /// CR 406.3a).
    #[cold]
    #[inline(never)]
    pub(super) fn has_toxic(&self, t: &GameTable, slot: L::Slot) -> bool {
        let object = self.object(slot);
        (object.on_battlefield() || !object.face().is_face_down()) && self.total_toxic(t, slot) != 0
    }

    /// Whether the permanent in `slot` has toxic by the layer results `d`, which a run of the
    /// layers may still be making: it asks after layer 6 has given and taken every ability
    /// (see [CR 613.1f](https://yawgatog.com/resources/magic-rules/#R6131f)).
    #[cold]
    #[inline(never)]
    pub fn row_has_toxic(&self, t: &GameTable, slot: L::Slot, d: &Derived<L>) -> bool {
        let granted = d.granted;
        keeps_its_own(self.copiable(slot), t, d.lost)
            || (self.grant_rows().iter().enumerate()).any(|(k, row)| {
                granted.has_row(k)
                    && row
                        .ability(t)
                        .is_some_and(|given| given.toxic_value().is_some())
            })
    }

    /// Whether an object that has left had toxic, as `row` says it last existed (see CR 608.2h).
    /// Its own toxic abilities, those a copy exception gave among them, alone count: the row
    /// keeps which effects gave it an ability, but not what ability each gave. Combat damage is matched with triggers while what dealt it is
    /// still on the battlefield, so its granted toxic counts there.
    #[cold]
    #[inline(never)]
    pub fn had_toxic(&self, t: &GameTable, row: &LastKnown<L>) -> bool {
        keeps_its_own(row.copiable, t, row.derived.lost)
    }
}
