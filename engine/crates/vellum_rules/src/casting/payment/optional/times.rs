//! A cost of sacrificed permanents or discarded cards that is paid several times at once, as
//! cumulative upkeep's is for each age counter.
//!
//! Implements: none. The optional cost is one of CR 118.12.

use vellum_card::cost::Chosen;
use vellum_card::{CostAction, ManaCost, Measure};

use super::{may_pay_with_cards, sacrificing};
use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::interpret::Run;
use crate::layout::Layout;
use crate::state::{Zone, ZoneKey};

/// `player` sacrifices or discards what `chosen` says `times` times over, or does not: one question
/// for all of them, about the objects `about`, which the payment keeps. A player with too few is not
/// asked (see CR 118.3). Returns whether they paid.
#[cold]
#[inline(never)]
pub(crate) fn may_give_up_times<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Seat,
    (action, chosen): (CostAction, &Chosen),
    times: u64,
    about: Bitboard<L::Slot>,
) -> Result<bool, Stop> {
    let Measure::Count(n) = chosen.measure else {
        unreachable!("the load check accepts only a number of objects");
    };
    let total = u64::from(n).saturating_mul(times);
    let Ok(count) = u8::try_from(total) else {
        // More than a cost holds, which only a player with as many objects could pay.
        let s = run.state();
        let held: Bitboard<L::Slot> = if action == CostAction::Discard {
            s.zone(ZoneKey::Of(player, Zone::Hand))
        } else {
            (s.battlefield().iter().copied())
                .filter(|&slot| s.controller(slot) == player)
                .collect()
        };
        return if s.each_token(held).count() < total {
            Ok(false)
        } else {
            Err(Full::here().into())
        };
    };
    let all = Chosen {
        measure: Measure::Count(count),
        ..*chosen
    };
    // The load check accepts only a sacrifice or a discard.
    let outcome = if action == CostAction::Discard {
        may_pay_with_cards(run, player, ManaCost::NONE, (action, &all), about)?
    } else {
        sacrificing::may_give_up(run, player, action, &all, about)?
    };
    Ok(outcome.did)
}
