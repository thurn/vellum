//! "Starting with you, each player may pay any amount of mana"
//! ([`vellum_card::ChoiceEffect::JoinMana`]).
//!
//! Implements: none. Each payment is one that `casting::payment` makes (see CR 118.12).

use vellum_card::Effect;

use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::casting::payment;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::interpret::scene::ThatMany;
use crate::interpret::{Outcome, Run};
use crate::layout::Layout;
use crate::layout::Number as _;

/// Asks each player in turn order from the controller how much mana they pay, and has them pay it
/// before the next is asked. Then carries out `then` with the sum of the payments as "that many",
/// which is zero where nobody paid. The outcome is that of `then`.
#[cold]
#[inline(never)]
pub(super) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    then: &'static Effect,
) -> Result<Outcome<L>, Stop> {
    let order: Vec<Seat> = (run.state())
        .players_in_turn_order_from(run.you(), run.state().players())
        .collect();
    let mut total = L::Count::ZERO;
    for player in order {
        let paid = payment::pay_any_mana(run, player, Some(total))?;
        total = total.checked_add(paid).ok_or(Full::here())?;
    }
    run.set_outcome(Outcome::of_count(Bitboard::EMPTY, total));
    let outer = std::mem::replace(&mut run.registers.that_many, ThatMany::JoinedTotal);
    let done = run.carry_out(then);
    run.registers.that_many = outer;
    done?;
    Ok(run.outcome())
}

impl<L: Layout> Run<'_, '_, L> {
    /// Whether "that many" here is the card's X, the total that join forces raised.
    pub(crate) fn has_joined_total(&self) -> bool {
        self.registers.that_many == ThatMany::JoinedTotal
    }
}
