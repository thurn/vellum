//! Graveyard ability loss from continuous effects that reach other zones
//! (`Modification::LoseAllAbilities` on `Objects::Everywhere`, e.g. Yixlid Jailer).
//!
//! Implements: none. Queries graveyard ability loss from layer 6 effects listed by `layers`.
//!
//! See [CR 613.1f] and see [CR 613.6]: ability-adding and ability-removing effects apply in layer
//! 6 in timestamp order, so a graveyard ability-loss effect removes all printed abilities of
//! matching cards in graveyards as well as any abilities granted to them with an earlier
//! timestamp. Games with no active effect reaching other zones skip these checks via
//! [`State::reaches_elsewhere`].
//!
//! [CR 613.1f]: https://yawgatog.com/resources/magic-rules/#R6131f
//! [CR 613.6]: https://yawgatog.com/resources/magic-rules/#R6136

use vellum_card::{Modification, Zone};

use crate::layout::{Layout, Queue};
use crate::state::State;
use crate::table::GameTable;

impl<L: Layout> State<L> {
    /// Whether the card in `slot` is in a graveyard and has lost all printed abilities to a
    /// continuous effect reaching other zones (see [CR 613.1f]). With no active effect reaching
    /// other zones, one check of [`State::reaches_elsewhere`].
    ///
    /// [CR 613.1f]: https://yawgatog.com/resources/magic-rules/#R6131f
    #[inline]
    pub fn lost_abilities_in_graveyard(&self, t: &GameTable, slot: L::Slot) -> bool {
        self.reaches_elsewhere()
            && self.object(slot).zone() == Zone::Graveyard
            && self.loses_abilities_elsewhere(t, slot)
    }

    /// Out-of-line check for [`State::lost_abilities_in_graveyard`].
    #[cold]
    #[inline(never)]
    fn loses_abilities_elsewhere(&self, t: &GameTable, slot: L::Slot) -> bool {
        let mut so_far = None;
        let removes = |m| matches!(m, Modification::LoseAllAbilities);
        self.elsewhere
            .iter()
            .copied()
            .any(|reach| self.reach_grants(t, slot, reach, &removes, &mut so_far))
    }

    /// The index in `self.elsewhere` and source timestamp of the latest continuous effect removing
    /// abilities from the card in `slot` in a graveyard, if any (see [CR 613.1f], see [CR 613.6]).
    ///
    /// [CR 613.1f]: https://yawgatog.com/resources/magic-rules/#R6131f
    /// [CR 613.6]: https://yawgatog.com/resources/magic-rules/#R6136
    #[cold]
    #[inline(never)]
    pub(crate) fn last_graveyard_ability_loss(
        &self,
        t: &GameTable,
        slot: L::Slot,
    ) -> Option<(usize, u16)> {
        if self.object(slot).zone() != Zone::Graveyard {
            return None;
        }
        let mut so_far = None;
        let removes = |m| matches!(m, Modification::LoseAllAbilities);
        let mut last = None;
        for (i, &reach) in self.elsewhere.iter().enumerate() {
            if self.reach_grants(t, slot, reach, &removes, &mut so_far) {
                last = Some((i, self.object(reach.source).timestamp()));
            }
        }
        last
    }
}
