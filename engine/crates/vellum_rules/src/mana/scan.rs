//! The payability prefilter and the solver's plans, each from one scan of a player's sources.
//!
//! A payment in play asks one question of a scan. The reference checks ([`crate::reference`])
//! ask whether a player can pay many costs at one position, and a scan does not depend on the
//! cost, so they share one ([`Scan`]).
//!
//! Implements: none. Shares a scan of the sources among the questions asked of it.

use vellum_card::mana::SymbolCount;
use vellum_kernel::UnsignedNumber;

use super::pool::payable_from;
use super::remembered::Paying;
use super::solver::{PlanRef, Plans, plans_from};
use super::sources::Sources;
use crate::bitboard::Bitboard;
use crate::card::ManaCost;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::replacement::event::Sink;
use crate::state::State;
use crate::table::GameTable;

/// The sources `player` has for payments of what `paying` is for, with nothing excluded.
pub(crate) struct Scan<'a, L: Layout> {
    s: &'a State<L>,
    t: &'a GameTable,
    player: Seat,
    paying: Paying<L>,
    sources: Sources<L>,
}

impl<'a, L: Layout> Scan<'a, L> {
    pub(crate) fn of(
        s: &'a State<L>,
        t: &'a GameTable,
        player: Seat,
        paying: Paying<L>,
    ) -> Result<Self, Full> {
        Ok(Self {
            s,
            t,
            player,
            paying,
            sources: Sources::of(s, t, player, Bitboard::EMPTY, paying)?,
        })
    }

    /// What [`super::payable`] answers for `cost`.
    pub(crate) fn payable(
        &self,
        cost: ManaCost<impl UnsignedNumber, impl SymbolCount>,
    ) -> Result<bool, Full> {
        let cost = L::payment_cost(cost);
        payable_from(
            &self.sources,
            self.s,
            self.t,
            self.player,
            cost,
            Bitboard::EMPTY,
            self.paying,
        )
    }

    /// What [`plans`] answers for `cost`.
    pub(crate) fn plans(
        &self,
        cost: ManaCost<impl UnsignedNumber, impl SymbolCount>,
        greedy: bool,
    ) -> Result<Plans<L>, Full> {
        let cost = L::payment_cost(cost);
        let (s, t, player) = (self.s, self.t, self.player);
        let (none, paying) = (Bitboard::EMPTY, self.paying);
        super::plans_matching(s, t, player, &mut { cost }, none, paying, |cost| {
            plans_from(
                &self.sources,
                s,
                t,
                &mut Sink::default(),
                player,
                cost,
                none,
                greedy,
                paying,
                (false, false),
                &mut |_, _| Ok(true),
            )
        })
    }
}

/// The plans a payment of `cost` for what `paying` is for offers, at most one per distinct
/// floating remainder, number of sources sacrificed and restricted mana spent
/// ([`Sources::outcome`]), in order of the fewest sacrificed, then the least mana left
/// floating. Sacrificing a source is a plan's own outcome (§10), but almost always a waste:
/// a plan that sacrifices more is offered only when it keeps strictly more later costs payable
/// than every plan sacrificing fewer. Under [`crate::profile::Payment::Greedy`] it is the
/// first plan in greedy order of those sacrificing the fewest, alone.
///
/// The human's payment ([`crate::Profile::taps_mana`]) offers the same plans, each tapping
/// the sources [`looking_ahead`] picks.
#[allow(clippy::too_many_arguments)]
pub fn plans<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    player: Seat,
    cost: ManaCost<impl UnsignedNumber, impl SymbolCount>,
    exclude: Bitboard<L::Slot>,
    greedy: bool,
    paying: Paying<L>,
) -> Result<Plans<L>, Full> {
    let cost = L::payment_cost(cost);
    plans_accepting::<L, false, false>(s, t, sink, player, cost, exclude, greedy, paying, |_, _| {
        Ok(true)
    })
}

/// Discards a plan that consumes permanents needed for the rest of the casting cost
/// before scoring or deduplicating it. The validator receives the original classes so it
/// can replay plans on a copy without scanning the sources again. With `CHECK_ALL`, even plans
/// that consume no sources can change the rules for spending the mana.
#[allow(clippy::too_many_arguments)]
pub(crate) fn plans_accepting<L: Layout, const CHECK: bool, const CHECK_ALL: bool>(
    s: &State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    player: Seat,
    cost: ManaCost<impl UnsignedNumber, impl SymbolCount>,
    exclude: Bitboard<L::Slot>,
    greedy: bool,
    paying: Paying<L>,
    mut accept: impl FnMut(&Sources<L>, PlanRef<'_, L>) -> Result<bool, Full>,
) -> Result<Plans<L>, Full> {
    let cost = L::payment_cost(cost);
    let sources = Sources::of(s, t, player, exclude, paying)?;
    plans_from(
        &sources,
        s,
        t,
        sink,
        player,
        cost,
        exclude,
        greedy,
        paying,
        (CHECK, CHECK_ALL),
        &mut accept,
    )
}
