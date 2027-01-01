//! The rollout policy for activated abilities whose cost mills and whose only effect adds mana:
//! Millikin's and Deranged Assistant's "{T}, Mill a card: Add {C}." Such an ability is no mana
//! ability (see CR 605.1a), so it is offered at priority, and scored as any other activation it
//! would let a rollout mill its own library away for mana it never spends.
//!
//! Also for a spell that costs its caster every permanent and their hand, which leaves nothing to win
//! with, so it is cast only to win at once, and for which permanent's once-a-turn offer of another
//! cost a spell uses up.

use vellum_engine::Layout;
use vellum_engine::card::{Ability, Amount, Behavior, Effect, Face, Players};

use super::Policy;
use crate::bounded::Quantity as _;

impl<L: Layout> Policy<'_, L> {
    /// The score of activating `a` when its cost mills and its only effect adds mana: 0, so a
    /// rollout never chooses it, or `None` for any other ability, which is scored as usual. It
    /// reads only the ability, which the activating player sees.
    #[inline]
    pub(super) fn milling_cost_worth(a: &Ability) -> Option<i32> {
        a.cost().mills()?;
        matches!(a.body(), Behavior::Data(e) if e.only_adds_mana()).then_some(0)
    }

    /// Whether the spell `f` ends the game for its caster: a player it targets loses at least as much
    /// life as the one opponent left has (see CR 704.5a). With several opponents the others would
    /// play on against a caster with nothing.
    #[cold]
    #[inline(never)]
    pub(super) fn wins_with(&self, f: &Face) -> bool {
        let Some(opponent) = self.enemies().sole() else {
            return false;
        };
        let life = self.obs.player(opponent).life().quantity_i64();
        (f.spell_ability()).is_some_and(|spell| {
            matches!(spell.body(), Behavior::Data(Effect::LoseLife {
                player: Players::Target(_),
                amount: Amount::Fixed(n),
            }) if life <= i64::from(*n))
        })
    }

    /// The score of using up the once-a-turn offer of the permanent in `slot` for the spell being
    /// cast: the fewest counters first, which keeps an offer that its counters limit for a larger
    /// spell, as time counters do.
    #[cold]
    #[inline(never)]
    pub(in crate::rollout) fn offer_pick(&self, slot: L::Slot) -> i32 {
        let counters = self.obs.shown().counters(slot);
        let count = counters.iter().map(|(_, n)| n.quantity_i64()).sum::<i64>();
        -i32::try_from(count.clamp(0, 1000)).unwrap_or(0)
    }
}
