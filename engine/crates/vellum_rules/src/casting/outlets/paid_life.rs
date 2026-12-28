//! Life that an effect lets a player pay for mana ([`vellum_card::Governed::PayLifeForMana`]) as
//! options beside the plans of a payment, for a player who taps their mana by hand
//! ([`vellum_kernel::profile::Profile::floats_for`]).
//!
//! A plan pays life only where the other sources cannot pay, so a player who would rather keep
//! their lands says so with these options, one payment at a time. An agent is not asked: its plans
//! hold every payment it needs.
//!
//! Implements: none. Offers payments that `mana::paid_life` carries out.

use crate::decision::{OPTIONS, Opt};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Queue};
use crate::mana::{self, ManualOption, Paying};
use crate::profile::Payment;
use crate::state::State;
use crate::table::GameTable;
use vellum_kernel::layout::PaymentCost;

use super::{Keeps, offered, simulate};

/// Whether a payment by plan by `player` offers more than its plans: outlets ([`offered`]) or life
/// to pay for mana.
#[inline]
pub(in crate::casting) fn beside_plans<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
) -> bool {
    offered(s, t, player) || (mana::may_offer_life(t) && offers_life(s, t, player))
}

#[cold]
#[inline(never)]
fn offers_life<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> bool {
    let have = mana::life_for_mana(s, t, player, Paying::NOTHING);
    s.profile().payment == Payment::KeepMostPayable
        && s.profile().floats_for(player)
        && mana::life_offers(s, t, player).any(|(life, _)| u64::from(life) <= have)
}

/// Adds to `out`, last, each payment of life for mana after which `keeps` says `cost` is still
/// payable. None once the mana in the pool pays it all.
pub(super) fn options<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    cost: PaymentCost<L>,
    keeps: Keeps<'_, L>,
    out: &mut L::Queue<Opt<L>, OPTIONS>,
) -> Result<(), Full> {
    if !mana::may_offer_life(t)
        || !offers_life(s, t, player)
        || mana::amounts_pay(s.player(player).mana().amounts(), cost)
    {
        return Ok(());
    }
    let have = mana::life_for_mana(s, t, player, Paying::NOTHING);
    for (life, color) in mana::life_offers(s, t, player) {
        if u64::from(life) > have {
            continue;
        }
        let option = ManualOption::PayLife { life, color };
        let after = simulate(s, t, |after, sink| {
            mana::manual_float(after, t, sink, player, option)
        })?;
        if keeps(&after, cost)? {
            out.push(option.into())?;
        }
    }
    Ok(())
}
