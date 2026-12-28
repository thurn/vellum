//! The beam me up that an effect gives a card in a graveyard, and what can't be returned to pay
//! for it.
//!
//! Implements: none. The casting rules implement beam me up (see CR 702.196).

use vellum_card::{Modification, Zone};

use super::zone_characteristics::Reach;
use crate::layout::Layout;
use crate::state::State;
use crate::table::GameTable;

/// The beam me up that effects give one card ([`Modification::GrantBeamMeUp`]).
#[derive(Clone, Copy, Debug)]
pub struct GivenBeamMeUp<L: Layout> {
    /// The first effect that gives it.
    pub reach: Reach<L>,
    /// Whether every effect that gives it says that its source can't be beamed up for it.
    pub exclude_source: bool,
    /// The permanent that can't be returned to pay for it. Each effect gives the card an ability of
    /// its own, so with two sources either may be returned, for the ability the other gives.
    pub excluded: Option<L::Slot>,
}

impl<L: Layout> State<L> {
    /// The beam me up that effects give the card in `slot` in its graveyard now, for a cost equal to
    /// its mana cost (see [CR 702.196a]): "Beam me up appears on some instants and sorceries. It
    /// represents two static abilities: one that functions while the card is in a player's
    /// graveyard and another that functions while the card is on the stack." A card that is a
    /// spell by now is read as it was in the graveyard it was cast from, so that the same creatures
    /// can pay as when its cast was offered.
    ///
    /// Grants and removals of abilities apply in timestamp order in layer 6 (see CR 613.1f).
    ///
    /// [CR 702.196a]: https://yawgatog.com/resources/magic-rules/#R702196a
    #[cold]
    #[inline(never)]
    pub fn beam_me_up_from(&self, t: &GameTable, slot: L::Slot) -> Option<GivenBeamMeUp<L>> {
        let at = (slot, Zone::Graveyard);
        let grants = |m| matches!(m, Modification::GrantBeamMeUp { .. });
        let removes = |m| matches!(m, Modification::LoseAllAbilities);
        let mut so_far = None;
        let mut found: Option<GivenBeamMeUp<L>> = None;
        for &reach in self.reaching() {
            if self.reach_grants_in(t, at, reach, &removes, &mut so_far) {
                found = None;
                continue;
            }
            if !self.reach_grants_in(t, at, reach, &grants, &mut so_far) {
                continue;
            }
            let part = self.reach_spec(t, reach).modifications[usize::from(reach.part)];
            let Modification::GrantBeamMeUp { exclude_source } = part else {
                unreachable!("the part that grants beam me up");
            };
            let source = exclude_source.then_some(reach.source);
            found = Some(match found {
                None => GivenBeamMeUp {
                    reach,
                    exclude_source,
                    excluded: source,
                },
                Some(before) => GivenBeamMeUp {
                    exclude_source: before.exclude_source && exclude_source,
                    excluded: before.excluded.filter(|_| before.excluded == source),
                    ..before
                },
            });
        }
        found
    }
}
