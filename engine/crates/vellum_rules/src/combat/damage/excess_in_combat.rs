//! The excess damage a step's combat damage deals to each permanent, for an ability that triggers
//! on it ([`crate::card::TriggerEvent::DealtExcessDamage`]). A game with no ability that triggers
//! on excess combat damage reads and notes nothing.
//!
//! Implements: none. The damage module declares CR 120.10.

use vellum_card::{Keywords, Types};
use vellum_kernel::{Number as _, UnsignedNumber as _};

use super::excess::Lasts;
use crate::continuous::layers;
use crate::fixed::Full;
use crate::layout::Layout;
use crate::replacement::event::Recipient;
use crate::state::{ObjectRef, State};
use crate::table::{Capability, GameTable};

/// What each permanent could be dealt before the step's combat damage without any of it being
/// excess damage. All of it is dealt at once (see [CR 510.2]: "all combat damage
/// that's been assigned is dealt simultaneously."), so what is excess is read of the total. Every permanent is read,
/// because an effect may deal the damage to another one than it was assigned to (see CR 614.9).
///
/// [CR 510.2]: https://yawgatog.com/resources/magic-rules/#R5102
pub(crate) struct ExcessInCombat<L: Layout> {
    before: Vec<Before<L>>,
}

/// One permanent before the damage.
struct Before<L: Layout> {
    permanent: ObjectRef<L>,
    lasts: Lasts,
    /// How many tokens it is: each of a stack is dealt lethal damage of its own.
    tokens: u64,
}

impl<L: Layout> ExcessInCombat<L> {
    /// Reads the permanents now, or nothing in a game where nothing triggers on excess combat damage.
    #[inline]
    pub(crate) fn before(s: &State<L>, t: &GameTable) -> Option<Self> {
        t.can(Capability::ExcessInCombat).then(|| Self::read(s, t))
    }

    #[cold]
    #[inline(never)]
    fn read(s: &State<L>, t: &GameTable) -> Self {
        let damaged = Types::CREATURE
            .union(Types::PLANESWALKER)
            .union(Types::BATTLE);
        let before = (s.battlefield().iter())
            .filter(|&&slot| s.types(t, slot).intersects(damaged))
            .map(|&slot| Before {
                permanent: s.object_ref(slot),
                lasts: Lasts::before_all(s, t, slot),
                tokens: s.multiplicity(slot),
            })
            .collect();
        Self { before }
    }

    /// Offers each permanent that was dealt excess damage to the triggers on it. `dealt` is what
    /// each source dealt to each recipient, after prevention and replacement. With a source that
    /// has deathtouch among them, 1 damage is lethal to a creature (see [CR 120.4a]): "Any amount
    /// of damage greater than 1 is excess damage if the source dealing that damage to a creature
    /// has deathtouch."
    ///
    /// [CR 120.4a]: https://yawgatog.com/resources/magic-rules/#R1204a
    #[cold]
    #[inline(never)]
    pub(crate) fn offer(
        self,
        s: &mut State<L>,
        t: &GameTable,
        dealt: &[(ObjectRef<L>, Recipient<L>, L::Count)],
    ) -> Result<(), Full> {
        layers::rederive(s, t)?;
        for before in self.before {
            let to = Recipient::Permanent(before.permanent);
            let parts = || (dealt.iter()).filter(|part| part.1 == to && !part.2.is_zero());
            let total = parts().fold(0_u64, |sum, part| sum.saturating_add(part.2.to_u64()));
            if total == 0 || !s.is_current(before.permanent) {
                continue;
            }
            let deathtouch = parts().any(|part| {
                let (keywords, _) = super::source_abilities(s, t, part.0);
                keywords.contains(Keywords::DEATHTOUCH)
            });
            let most = before.lasts.lethal(deathtouch).unwrap_or(u64::MAX);
            let excess = total.saturating_sub(most.saturating_mul(before.tokens));
            if excess == 0 {
                continue;
            }
            let excess = L::Count::try_from_u64(excess).ok_or(Full::here())?;
            crate::stack::trigger::dealt_excess(s, t, before.permanent, excess, true)?;
        }
        Ok(())
    }
}
