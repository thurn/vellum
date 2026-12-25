//! Totals that a static ability's condition or amount reads: the mana values among the cards in
//! graveyards, and the counters of every kind on a permanent.
//!
//! Implements: none. CR 202 and CR 122 define a mana value and a counter elsewhere.

use crate::ids::Seat;
use crate::layout::{Layout, Number as _};
use crate::object::Flag;
use crate::state::State;
use crate::static_ability::GraveyardScope;
use crate::table::GameTable;

impl<L: Layout> State<L> {
    /// The number of different mana values among the cards in the graveyards `scope` names for
    /// `you` (see [CR 202.3]): "The mana value of an object is a number equal to the total amount
    /// of mana in its mana cost, regardless of color." A land's is 0, which counts as one of
    /// them. A token or a copy in a graveyard is not a card (see CR 108.2b).
    ///
    /// [CR 202.3]: https://yawgatog.com/resources/magic-rules/#R2023
    #[cold]
    #[inline(never)]
    pub fn mana_values_in_graveyard_scope(
        &self,
        t: &GameTable,
        scope: GraveyardScope,
        you: Option<Seat>,
    ) -> usize {
        let mut values: Vec<u64> = Vec::new();
        for player in self.graveyard_owners(scope, you).in_seat_order() {
            for &slot in self.graveyard(player) {
                let object = self.object(slot);
                if !object.is_token() && !object.flags().has(Flag::Copy) {
                    values.push(self.mana_value(t, slot));
                }
            }
        }
        crate::sorting::sort(&mut values);
        values.dedup();
        values.len()
    }

    /// The counters of every kind on the permanent in `slot`, those of each token of a stack
    /// counted (see [CR 122.1]): "A counter is a marker placed on an object or player".
    ///
    /// [CR 122.1]: https://yawgatog.com/resources/magic-rules/#R1221
    #[cold]
    #[inline(never)]
    pub fn all_counters_on_each(&self, slot: L::Slot) -> usize {
        let counters = usize::try_from(self.counters(slot).total().to_i64()).unwrap_or(0);
        counters.saturating_mul(usize::try_from(self.multiplicity(slot)).unwrap_or(usize::MAX))
    }
}
