//! The miracle that effects give a card in a hand.
//!
//! Implements: none. The rules crate's `keywords::miracle` implements miracle (see CR 702.94).

use vellum_card::{ManaCost, Modification, Zone};

use super::zone_characteristics::Reach;
use crate::layout::Layout;
use crate::state::State;
use crate::table::GameTable;

impl<L: Layout> State<L> {
    /// Each miracle that an effect gives the card in `slot` as a card in its owner's hand, with
    /// its cost, in the order the effects apply ([`Modification::GrantMiracle`]; see
    /// [CR 702.94a]): "Miracle is a static ability linked to a triggered ability." Two effects
    /// give the card two miracle abilities. The filter sees the card after any changes to its
    /// types or colors, since layer 6 gives abilities (see CR 613.1f).
    ///
    /// The layer results must be up to date, since they list the effects that reach a hand.
    ///
    /// [CR 702.94a]: https://yawgatog.com/resources/magic-rules/#R70294a
    pub fn miracles_given(
        &self,
        t: &GameTable,
        slot: L::Slot,
    ) -> impl Iterator<Item = (Reach<L>, ManaCost)> {
        let grants = |m| matches!(m, Modification::GrantMiracle(_));
        let mut so_far = None;
        self.reaching().iter().filter_map(move |&reach| {
            if !self.reach_grants_in(t, (slot, Zone::Hand), reach, &grants, &mut so_far) {
                return None;
            }
            let part = self.reach_spec(t, reach).modifications[usize::from(reach.part)];
            let Modification::GrantMiracle(cost) = part else {
                unreachable!("the part that grants miracle");
            };
            Some((reach, cost))
        })
    }
}
