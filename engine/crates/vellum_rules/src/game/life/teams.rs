//! Life that several teammates who share one life total lose in one event.
//!
//! Implements: none. The parent module declares the rules of losing life.

use std::cell::Cell;

use vellum_card::Players;
use vellum_kernel::Number as _;

use crate::fixed::Full;
use crate::game::radiation::LifeLossCause;
use crate::interpret::{Outcome, Run};
use crate::layout::Layout;

/// [`lose_instruction`](super::lose_instruction) where teammates share one life total: each of
/// `players` loses `amount` life as they would alone, and what replaces a loss that would leave the
/// team's total at 0 or less counts what its other players are to lose in the same event. If it
/// applies, they lose nothing.
#[cold]
#[inline(never)]
pub(super) fn lose<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
    amount: L::Life,
    cause: LifeLossCause,
) -> Result<Outcome<L>, Full> {
    let left = Cell::new(run.scene().players(players));
    super::change(
        run,
        players,
        |game, player| {
            if !left.get().contains(player) {
                return Ok(());
            }
            left.set(left.get().without(player));
            let teammates = left.get().intersection(game.state.teammates_of(player));
            let yet = (amount.to_i64())
                .checked_mul(teammates.count().into())
                .ok_or_else(Full::here)?;
            game.sink.teammates_lose = yet;
            let done = super::lose_from(game, player, amount, cause);
            if std::mem::take(&mut game.sink.teammates_lose) != yet {
                left.set(left.get().without_all(teammates));
            }
            done
        },
        amount.is_zero(),
    )
}
