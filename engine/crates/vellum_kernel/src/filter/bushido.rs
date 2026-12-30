//! The abilities a permanent has while the layers run, for adding up its bushido
//! ([`Amount::BushidoPoints`](vellum_card::Amount::BushidoPoints)).
//!
//! Implements: none. Finds the abilities an object has (see CR 613.1f).

use vellum_card::{Ability, AbilityIx};

use crate::layout::Layout;
use crate::object::{AbilityMask, Derived};
use crate::state::State;
use crate::table::GameTable;

impl<L: Layout> State<L> {
    /// Visits each ability the permanent in `slot` has by the layer results `d`, which a run of
    /// the layers may still be making: it is asked after layer 6 has given and taken every
    /// ability (see CR 613.1f). Its own it has not lost, those of merged cards and copy
    /// exceptions, and those effects gave it.
    #[cold]
    #[inline(never)]
    pub fn row_abilities(
        &self,
        t: &GameTable,
        slot: L::Slot,
        d: &Derived<L>,
        visit: &mut dyn FnMut(&'static Ability),
    ) {
        let copiable = self.copiable(slot);
        if !d.lost.beyond_mana() {
            for (n, ability) in (0u8..).zip(copiable.face(t).abilities) {
                if !d.lost.contains(AbilityIx::new(n)) {
                    visit(ability);
                }
            }
            let copiable = self.text_values(slot);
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
        for (k, row) in self.grant_rows().iter().enumerate() {
            if d.granted.has_row(k)
                && let Some(given) = row.ability(t)
            {
                visit(given);
            }
        }
    }
}
