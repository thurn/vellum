//! "Each player may pay any amount of mana"
//! ([`vellum_card::PlayersEffect::PayManaInTurns`]).
//!
//! Implements: none. Each payment is one that `casting::payment` makes (see CR 118.12).

use vellum_card::Players;
use vellum_kernel::Number as _;

use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::casting::payment;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::interpret::{Outcome, Run};
use crate::layout::{Layout, PerPlayer, Table};

/// Asks each of `players` once, in turn order from the active player (see CR 101.4), how much
/// mana they pay, and has them pay it before the next is asked, so each sees what those before
/// them paid. What each paid is kept for [`vellum_card::Amount::ManaPaidThisWayBy`]. The
/// outcome's count is what all of them paid.
#[cold]
#[inline(never)]
pub(super) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
) -> Result<Outcome<L>, Stop> {
    let order: Vec<Seat> = run.in_turn_order(players).collect();
    let mut paid: PerPlayer<L, L::Count> = Table::filled(L::Count::ZERO);
    let mut total = L::Count::ZERO;
    for player in order {
        let mana = payment::pay_any_mana(run, player, None)?;
        paid[player.index()] = mana;
        total = total.checked_add(mana).ok_or(Full::here())?;
    }
    run.registers.mana_paid = Some(Box::new(paid));
    Ok(Outcome::of_count(Bitboard::EMPTY, total))
}
