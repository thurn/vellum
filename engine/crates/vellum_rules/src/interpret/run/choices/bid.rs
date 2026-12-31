//! "Each player may bid life" ([`vellum_card::ChoiceEffect::BidLife`]).
//!
//! Implements: none. The rule on choices made on resolution belongs to the choices module.

use vellum_card::{Players, Prompt, Purpose};
use vellum_kernel::chosen::ChosenValue;
use vellum_kernel::event::Event;

use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::ids::Seat;
use crate::interpret::{Outcome, Run};
use crate::layout::Layout;

/// The highest bid there is: a number a player chooses is held in a byte.
const MOST: u8 = u8::MAX;

/// The controller bids first, any number, and then each player in turn order answers with a
/// number above the high bid to top it, or with any other to pass, until the turn comes back to
/// the high bidder (see CR 608.2d). A player who passed is asked again if the high bid changes
/// hands. The high bidder becomes "the chosen player" and the high bid "that much".
#[cold]
#[inline(never)]
pub(super) fn life<L: Layout>(run: &mut Run<'_, '_, L>) -> Result<Outcome<L>, Stop> {
    let Some(mut player) = run.one(Players::You) else {
        return Ok(Outcome::NOTHING);
    };
    // A player who has left the game takes no turn bidding.
    if !run.state().players().contains(player) {
        player = run.state().next_player(player);
    }
    let mut winner = player;
    let mut high = ask(run, player, 0)?;
    announce(run, player, high);
    player = run.state().next_player(player);
    while player != winner && high < MOST {
        let bid = ask(run, player, u16::from(high) + 1)?;
        if bid > high {
            (winner, high) = (player, bid);
            announce(run, player, high);
        }
        player = run.state().next_player(player);
    }
    run.remember_chosen(ChosenValue::Player(winner));
    Ok(Outcome::of(Bitboard::EMPTY, u32::from(high))?)
}

/// The controller opens with `opening`, and then the players of `bidders` answer in turn order
/// with a number above the high bid to top it, or with any other to pass, until the turn comes
/// back to the high bidder (see CR 608.2d). A player who passed is asked again if the high bid
/// changes hands. A bid may be above the bidder's life total, as a number chosen is no payment.
/// Without another player among `bidders` the opening bid stands.
#[cold]
#[inline(never)]
pub(super) fn between<L: Layout>(
    run: &mut Run<'_, '_, L>,
    bidders: Players,
    opening: u8,
) -> Result<Outcome<L>, Stop> {
    let Some(you) = run.one(Players::You) else {
        return Ok(Outcome::NOTHING);
    };
    let (mut winner, mut high) = (you, opening);
    announce(run, winner, high);
    let order = run.in_turn_order(bidders);
    // The high bidder is always among `order`, so the rounds end there.
    if order.clone().any(|player| player == you) {
        for player in order.cycle().skip_while(|&player| player != you).skip(1) {
            if player == winner || high == MOST {
                break;
            }
            let bid = ask(run, player, u16::from(high) + 1)?;
            if bid > high {
                (winner, high) = (player, bid);
                announce(run, player, high);
            }
        }
    }
    run.remember_chosen(ChosenValue::Player(winner));
    Ok(Outcome::of(Bitboard::EMPTY, u32::from(high))?)
}

/// Asks `player` for a number, of which those from `least` up are bids.
fn ask<L: Layout>(run: &mut Run<'_, '_, L>, player: Seat, least: u16) -> Result<u8, Stop> {
    let prompt = Prompt::new(Purpose::BidLife).count(least);
    let (game, resolution) = run.resolving();
    let number = resolution.answer_range(game, player, prompt, L::Count::from(MOST))?;
    Ok(vellum_kernel::UnsignedNumber::to_u8_saturating(number))
}

/// Every player learns each bid that stands.
fn announce<L: Layout>(run: &mut Run<'_, '_, L>, player: Seat, bid: u8) {
    let value = ChosenValue::Number(bid);
    run.game().sink.note(Event::ValueChosen { player, value });
}
