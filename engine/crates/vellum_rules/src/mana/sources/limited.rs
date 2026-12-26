//! The sources of a payment that only mana from permanents of one subtype may make
//! (`CastingOption::AlternativeFrom`): those permanents, and the floating mana they made.
//!
//! Implements: none. Limits the payments of the mana planner.

use super::super::KINDS;
use super::super::colored::Colored;
use super::super::remembered::Paying;
use super::super::solver::PlanRef;
use super::Sources;
use super::production::{Production, SourceScan, source_unless_changed};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{Derived, State};

/// [`SourceScan::classify`] for a payment whose mana is limited. Another effect may add mana as a
/// source is tapped ("Whenever you tap a nonland permanent for mana, add one mana of any type that
/// permanent produced."). The source did not make that mana, so it can't pay, and a source whose
/// mana is only added to counts as one that makes its own mana alone.
#[cold]
#[inline(never)]
pub(super) fn classify<L: Layout>(
    scan: &SourceScan<'_, L>,
    slot: L::Slot,
    d: &Derived<L>,
) -> Result<Production<L::Slot>, Full> {
    let found = scan.classify(slot, d);
    if let Production::Sequence = found
        && !scan.firsts.plans(d)
        && let Some(changes) = &scan.changes
    {
        let changes = changes.matching(scan.s, scan.t, slot)?;
        if changes.multiplier == 1
            && !changes.can_replace()
            && let Some(plain) =
                source_unless_changed(scan.s, scan.t, scan.player, slot, d, |_| false)
        {
            return Ok(Production::Classes {
                plain: Some(plain),
                restricted: None,
            });
        }
    }
    Ok(found)
}

/// What few payments ask of the mana of their sources: behind one pointer, since every scan of a
/// player's sources makes and drops it.
#[derive(Clone, Debug)]
pub(super) struct Apart<L: Layout> {
    /// The floating mana the payment may spend, where only some of the player's mana pays for it.
    pool: Option<[L::Mana; KINDS]>,
    /// The mana among the sources that can't pay generic mana ([`crate::mana::colored`]).
    colored: Option<Colored<L>>,
}

impl<L: Layout> Default for Apart<L> {
    fn default() -> Self {
        Apart {
            pool: None,
            colored: None,
        }
    }
}

impl<L: Layout> Sources<L> {
    /// The mana among these that can't pay generic mana, if there is any.
    #[inline]
    pub(in crate::mana) fn colored(&self) -> Option<&Colored<L>> {
        self.apart.as_ref()?.colored.as_ref()
    }

    /// Notes that `colored` is among these sources' mana.
    pub(in crate::mana) fn set_colored(&mut self, colored: Colored<L>) {
        self.apart.get_or_insert_default().colored = Some(colored);
    }

    /// Notes which of `player`'s floating mana `paying`, whose mana is limited, may spend.
    #[cold]
    #[inline(never)]
    pub(super) fn limit(&mut self, s: &State<L>, player: Seat, paying: Paying<L>) {
        self.apart.get_or_insert_default().pool = Some(paying.pool(s, player));
    }

    /// Whether only some of the player's mana may pay.
    #[inline]
    pub(in crate::mana) fn is_limited(&self) -> bool {
        self.apart
            .as_ref()
            .is_some_and(|apart| apart.pool.is_some())
    }

    /// The floating mana of `player`, whose sources these are, that the payment may spend.
    #[inline]
    pub(in crate::mana) fn pool(&self, s: &State<L>, player: Seat) -> [L::Mana; KINDS] {
        match self.apart.as_ref().and_then(|apart| apart.pool) {
            Some(pool) => pool,
            None => s.player(player).mana().amounts(),
        }
    }

    /// Whether the plan `p` spends on a cost of `total` mana only mana that may pay for it, and none
    /// that another effect added as a source was tapped, and pays its `snow` {S} symbols with mana
    /// of snow sources (see CR 107.4h).
    #[inline]
    pub(in crate::mana) fn keeps_limit(&self, p: PlanRef<'_, L>, total: u64, snow: u64) -> bool {
        let least = if self.is_limited() { total } else { snow };
        least == 0 || self.counted(p, total) >= least
    }
}
