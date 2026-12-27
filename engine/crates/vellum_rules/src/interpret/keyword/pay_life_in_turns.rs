//! "Starting with you, each player may pay any amount of life. Repeat this process until no one
//! pays life" ([`vellum_card::PlayersEffect::PayLifeInTurns`]).
//!
//! Implements: none. Each payment is one that `casting::payment` makes (see CR 119.4).

use vellum_card::Players;
use vellum_kernel::Number as _;

use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::casting::payment;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::interpret::{Outcome, Run};
use crate::layout::{Layout, PerPlayer, Table};

/// Asks each of `players` in turn order from the spell's controller how much life they pay, and
/// goes round again until everyone has paid nothing in one round. A player who paid nothing in
/// one round is asked again in the next. Each payment is a separate loss of life, and lowers what
/// the player can pay later, so the rounds end. What each paid in all is kept for
/// [`vellum_card::Amount::LifePaidThisWayBy`]. The outcome's count is what all of them paid.
#[cold]
#[inline(never)]
pub(super) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
) -> Result<Outcome<L>, Stop> {
    let named = run.scene().players(players);
    let order: Vec<Seat> = (run.state())
        .players_in_turn_order_from(run.you(), named)
        .collect();
    let mut paid: PerPlayer<L, L::Count> = Table::filled(L::Count::ZERO);
    let mut total = L::Count::ZERO;
    loop {
        let before = total;
        for &player in &order {
            let life = payment::pay_any_life(run, player)?;
            let theirs = &mut paid[player.index()];
            *theirs = theirs.checked_add(life).ok_or(Full::here())?;
            total = total.checked_add(life).ok_or(Full::here())?;
        }
        if total == before {
            break;
        }
    }
    run.keep_life_paid(paid);
    Ok(Outcome::of_count(Bitboard::EMPTY, total))
}
