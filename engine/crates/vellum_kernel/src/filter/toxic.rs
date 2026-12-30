//! Whether an object has toxic ([`Filter::WithToxic`](vellum_card::Filter::WithToxic)), and the
//! total toxic value of one ([`Amount::TotalToxic`](vellum_card::Amount::TotalToxic)).
//!
//! Implements: none. Finds the toxic abilities among those an object has (see CR 702.164b).

use vellum_card::{Ability, AbilityIx, Face};

use crate::layout::Layout;
use crate::object::{AbilityMask, Derived};
use crate::query::Copiable;
use crate::state::{LastKnown, State};
use crate::table::GameTable;

/// Whether `face` prints a toxic ability.
pub fn prints_toxic(face: &Face) -> bool {
    face.abilities.iter().any(|a| a.toxic_value().is_some())
}

/// Calls `visit` with each ability of its own that a permanent with the copiable values `copiable`
/// still has once it has lost the abilities in `lost`: those of its face, of a card merged under it
/// and those that a copy exception gave it. One that a copy exception gave is among the copiable
/// values (see [CR 707.9a]): "This ability becomes part of the copiable values for the copy, along
/// with any other abilities that were copied."
///
/// [CR 707.9a]: https://yawgatog.com/resources/magic-rules/#R7079a
fn each_of_its_own<L: Layout>(
    copiable: Copiable<L>,
    t: &GameTable,
    lost: L::AbilityMask,
    visit: &mut dyn FnMut(&'static Ability),
) {
    if lost.beyond_mana() {
        return;
    }
    for (n, ability) in (0u8..).zip(copiable.face(t).abilities) {
        if !lost.contains(AbilityIx::new(n)) {
            visit(ability);
        }
    }
    each_beyond_face(copiable, t, lost, visit);
}

/// The part of [`each_of_its_own`] that is on no face up: what a permanent with exchanged text has
/// ([`State::exchanged_text`]), whose own face has given its abilities away.
fn each_beyond_face<L: Layout>(
    copiable: Copiable<L>,
    t: &GameTable,
    lost: L::AbilityMask,
    visit: &mut dyn FnMut(&'static Ability),
) {
    if lost.beyond_mana() {
        return;
    }
    for (card, face) in copiable.merged_faces(t) {
        t.def(card)
            .face(face)
            .abilities
            .iter()
            .for_each(&mut *visit);
    }
    for (card, face, grant) in copiable.given_abilities(t) {
        visit(&t.def(card).face(face).grants[grant.index()]);
    }
}

/// Whether one of those abilities ([`each_of_its_own`]) is toxic.
fn keeps_its_own<L: Layout>(copiable: Copiable<L>, t: &GameTable, lost: L::AbilityMask) -> bool {
    let mut toxic = false;
    each_of_its_own(copiable, t, lost, &mut |ability| {
        toxic |= ability.toxic_value().is_some();
    });
    toxic
}

/// Whether one of the abilities of exchanged text ([`each_beyond_face`]) is toxic.
fn has_toxic_beyond_face<L: Layout>(
    text: Copiable<L>,
    t: &GameTable,
    lost: L::AbilityMask,
) -> bool {
    let mut toxic = false;
    each_beyond_face(text, t, lost, &mut |ability| {
        toxic |= ability.toxic_value().is_some();
    });
    toxic
}

impl<L: Layout> LastKnown<L> {
    /// Calls `visit` with each ability of its own that a permanent had as it last existed (see CR
    /// 608.2h). One that another object's effect gave it is not among them: the row keeps which
    /// effects gave it an ability, but not what ability each gave.
    #[cold]
    #[inline(never)]
    pub fn each_own_ability(&self, t: &GameTable, visit: &mut dyn FnMut(&'static Ability)) {
        each_of_its_own(self.copiable, t, self.derived.lost, visit);
    }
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
        (self.exchanged_text(slot)).map_or_else(
            || keeps_its_own(self.copiable(slot), t, d.lost),
            |text| has_toxic_beyond_face(text, t, d.lost),
        ) || (self.grant_rows().iter().enumerate()).any(|(k, row)| {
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
