//! The loyalty counters that damage removes from planeswalkers, for the abilities that trigger on
//! counters being removed ([`vellum_card::TriggerEvent::CountersRemoved`]).
//!
//! The kernel takes the counters off as it marks the damage, with no event of their own
//! ([`State::mark_damage`]). Several sources may deal damage to one planeswalker at the same time,
//! and those counters are then all removed at once. So the loyalty of each permanent is read
//! before all of that damage and compared with what it is after, and each that lost some is
//! matched once.
//!
//! Implements: none. The damage module declares the results of damage (see CR 120.3c).

use vellum_kernel::Number as _;
use vellum_kernel::reference::Permanent;

use crate::continuous::layers;
use crate::fixed::Full;
use crate::layout::Layout;
use crate::replacement::event::MatchedEvent;
use crate::stack::trigger;
use crate::state::{CounterKind, ObjectRef, State};
use crate::table::{Capability, GameTable};

/// A permanent and the loyalty counters it had before the damage.
pub(crate) type Had<L> = (ObjectRef<L>, <L as Layout>::Count);

/// The loyalty of every permanent with any before damage that several sources deal at once, in a
/// game with an ability that asks, and `None` in any other, which pays one test.
#[inline]
pub(crate) fn before<L: Layout>(s: &State<L>, t: &GameTable) -> Option<Vec<Had<L>>> {
    t.can(Capability::WatchesLoyaltyLost).then(|| all(s))
}

#[cold]
#[inline(never)]
fn all<L: Layout>(s: &State<L>) -> Vec<Had<L>> {
    (s.battlefield().iter())
        .map(|&slot| {
            (
                s.object_ref(slot),
                s.counters_of(slot, CounterKind::Loyalty),
            )
        })
        .filter(|(_, loyalty)| !loyalty.is_zero())
        .collect()
}

/// The loyalty of `permanent` before one source deals noncombat damage to it, in a game with an
/// ability that asks. Combat damage, and what several sources deal at once, is compared once all
/// of it is dealt instead ([`before`]).
#[inline]
pub(super) fn before_one<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    permanent: Permanent<L>,
    combat: bool,
) -> Option<Had<L>> {
    if !t.can(Capability::WatchesLoyaltyLost) || combat || s.deals_at_once() {
        return None;
    }
    let loyalty = s.counters_of(permanent.slot(), CounterKind::Loyalty);
    Some((permanent.into(), loyalty))
}

/// Matches the loyalty counters that each permanent of `before` has lost since then, once for each
/// permanent that lost any. One with no loyalty left is still on the battlefield, since state-based
/// actions are checked only later (see CR 704.3).
#[cold]
#[inline(never)]
pub(crate) fn announce<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    before: &[Had<L>],
) -> Result<(), Full> {
    for &(object, had) in before {
        if !s.is_current(object) {
            continue;
        }
        let kind = CounterKind::Loyalty;
        let lost = had.checked_sub(s.counters_of(object.slot, kind));
        let Some(amount) = lost.filter(|lost| !lost.is_zero()) else {
            continue;
        };
        layers::rederive(s, t)?;
        let removed = MatchedEvent::CountersRemoved {
            object,
            kind,
            amount,
            by: None,
        };
        trigger::match_built(s, t, &removed)?;
    }
    Ok(())
}
