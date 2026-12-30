//! Draws in a game with a card that replaces whole instructions to draw
//! ([`Replaced::DrawOfAny`]): the instructions are rewritten first ([`draw_plan`]), then their
//! cards are drawn. Out of line, so that a game with no such card pays one test.
//!
//! Implements: none. Orders the draws of its parent module.

use super::{Drawn, draw_cards};
use crate::bitboard::Bitboard;
#[cfg(doc)]
use crate::card::Replaced;
use crate::fixed::Full;
use crate::game::Game;
use crate::ids::Seat;
use crate::interpret::Outcome;
use crate::layout::Layout;
use crate::replacement::{self, DrawShare, draw_plan};
use vellum_kernel::format::SimultaneousDraws;

/// Each of `drawers`, players in turn order with the number each is told to draw, draws as the
/// rewritten instructions say, and so do the players those add. `record` takes the cards of the
/// instructions that no effect rewrote.
#[cold]
#[inline(never)]
pub(crate) fn draw_each<L: Layout>(
    game: &mut Game<'_, L>,
    drawers: &[(Seat, L::Count)],
    cycled: Option<replacement::CycledDraw<L>>,
    record: Option<&mut Bitboard<L::Slot>>,
) -> Result<(), Full> {
    let shares = draw_plan(game, drawers)?;
    let mut drawing = shares.iter().filter(|share| share.cards > 0);
    let first = drawing.next().map(|share| share.player);
    let several = drawing.any(|share| Some(share.player) != first);
    if several && game.table.format().simultaneous_draws() != SimultaneousDraws::Together {
        return deal(game, &shares, cycled, record);
    }
    let mut record = record;
    for player in game.state.players_in_turn_order(game.state.players()) {
        for share in shares.iter().filter(|share| share.player == player) {
            draw_share(game, share, share.cards, cycled, record.as_deref_mut())?;
            // See CR 104.1: "A game ends immediately when a player wins".
            if game.state.outcome().is_some() {
                return Ok(());
            }
        }
    }
    Ok(())
}

/// Several players draw `shares` one card each in turn, by the shared-deck format's rule
/// ([`super::alternately`]).
fn deal<L: Layout>(
    game: &mut Game<'_, L>,
    shares: &[DrawShare<L>],
    cycled: Option<replacement::CycledDraw<L>>,
    mut record: Option<&mut Bitboard<L::Slot>>,
) -> Result<(), Full> {
    let order = game.state.players_in_turn_order(game.state.players());
    for round in 0_u64.. {
        let mut drew = false;
        for player in order.clone() {
            // The share that has the card this player draws in this round.
            let mut before = round;
            let share = shares.iter().find(|share| {
                if share.player != player {
                    return false;
                }
                let holds = before < share.cards;
                if !holds {
                    before -= share.cards;
                }
                holds
            });
            let Some(share) = share else {
                continue;
            };
            drew = true;
            draw_share(game, share, 1, cycled, record.as_deref_mut())?;
            if game.state.outcome().is_some() {
                return Ok(());
            }
        }
        if !drew {
            break;
        }
    }
    Ok(())
}

/// Draws `cards` of the cards of `share`.
fn draw_share<L: Layout>(
    game: &mut Game<'_, L>,
    share: &DrawShare<L>,
    cards: u64,
    cycled: Option<replacement::CycledDraw<L>>,
    record: Option<&mut Bitboard<L::Slot>>,
) -> Result<(), Full> {
    let record = if share.rewritten() { None } else { record };
    share.with_applied(game, |game| {
        draw_cards(game, share.player, cards, cycled, record)
    })
}

/// [`super::instruction`] where the instruction may be replaced as a whole: each of `drawers`
/// is told to draw `count` cards. A player who draws only because of a replacement is not
/// one of the instructed players, so their cards are not in the outcome.
#[cold]
#[inline(never)]
pub(super) fn instruction<L: Layout>(
    game: &mut Game<'_, L>,
    drawers: impl Iterator<Item = Seat>,
    count: L::Count,
    cycled: Option<replacement::CycledDraw<L>>,
) -> Result<Outcome<L>, Full> {
    let drawers: Vec<_> = drawers.map(|player| (player, count)).collect();
    let before = game.sink.drawn_tally;
    let mut drawn = Drawn::NOTHING;
    draw_each(game, &drawers, cycled, Some(&mut drawn.cards))?;
    let after = &game.sink.drawn_tally;
    drawn.number = (drawers.iter())
        .map(|(player, _)| after[player.index()].wrapping_sub(before[player.index()]))
        .sum();
    drawn.outcome()
}
