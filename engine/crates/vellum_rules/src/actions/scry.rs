//! Scry ([CR 701.22](https://yawgatog.com/resources/magic-rules/#R70122)).
//!
//! Implements: CR 701.22, CR 701.22b, CR 701.22d

use vellum_card::{Act, Amount, Players, prompt};

use crate::bitboard::Bitboard;
use crate::card::{Part, Prompt, Purpose, Stop};
use crate::fixed::Full;
use crate::game::Game;
use crate::ids::Seat;
use crate::interpret::choices;
use crate::interpret::{Outcome, Run};
use crate::layout::{Layout, Number, Queue};
use crate::replacement::amounts;
use crate::replacement::event::{Event, EventKind};
use crate::resolution::Resolution;
use crate::state::TurnFlag;
use crate::zone::Place;
use crate::zones::{drawing, library};
use vellum_kernel::reference::Library;

/// `player` scries `n`
/// ([CR 701.22a](https://yawgatog.com/resources/magic-rules/#R70122a)): "To 'scry N' means
/// to look at the top N cards of your library, then put any number of them on the bottom
/// of your library in any order and the rest on top of your library in any order."
///
/// The cards for the bottom are chosen one at a time, each going under the ones before,
/// until the player is done; then those left are chosen one at a time from the top down.
/// Every arrangement is one sequence of answers. [CR 701.22b](https://yawgatog.com/resources/magic-rules/#R70122b):
/// "If a player is instructed to scry 0, no scry event occurs. Abilities that trigger whenever
/// a player scries won't trigger." Returns how many cards the player looked at, which effects that
/// add to the number they scry have raised.
pub fn scry<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &mut Resolution<'_, L>,
    player: Seat,
    n: u32,
) -> Result<u32, Stop> {
    // CR 701.22b: "If a player is instructed to scry 0, no scry event occurs", so there is none
    // to replace.
    let n = if n == 0 {
        0
    } else {
        match amounts::scried(game, player, n)? {
            amounts::Scried::Scry(n) => n,
            // The draws replace the whole scry: no card is looked at and nothing that triggers
            // on scrying does (see CR 614.6).
            amounts::Scried::Draw(cards, by) => {
                draw_instead(game, player, cards, by)?;
                return Ok(0);
            }
        }
    };
    let left = library::top(game.state, player, n);
    let looked = game.state.unstacked(left).count();
    game.state.look(game.sink, player, left);
    let (top, bottom) = split(game, resolution, player, left)?;
    if n > 0 {
        let bottom = L::Count::try_from_i64(i64::from(bottom)).ok_or(Full::here())?;
        game.sink.note(Event::Scry {
            player,
            top,
            bottom,
        });
        (game.state).flag_turn(game.table, TurnFlag::Scried, player);
        // CR 701.22d: "An ability that triggers whenever a player scries triggers after the
        // process described in rule 701.22a is complete, even if some or all of those actions
        // were impossible." So a scry of an empty library triggers it.
        if game.table.listens_anywhere().hears(EventKind::Acted) {
            let looked = L::Count::try_from_u64(u64::from(looked)).ok_or(Full::here())?;
            crate::stack::trigger::player_acted_amount(
                game.state,
                game.table,
                player,
                Act::Scry,
                looked,
            )?;
            // "Whenever you choose to put one or more cards on the bottom of your library while
            // scrying": once for the whole scry, whose choice of cards for the bottom is one step
            // of it. CR 701.22a: "To 'scry N' means to look at the top N cards of your library,
            // then put any number of them on the bottom of your library in any order and the rest
            // on top of your library in any order."
            if bottom > L::Count::ZERO {
                crate::stack::trigger::player_acted_amount(
                    game.state,
                    game.table,
                    player,
                    Act::ScryBottom,
                    bottom,
                )?;
            }
        }
    }
    Ok(looked)
}

/// Has `player` deal out the cards `left`, the top of a library, between its bottom and its top
/// in one prompt: the cards for the bottom, at most all of them, then the order of the rest on
/// top ([`scry`]). The library may be another player's, as a fateseal's is. Returns how many
/// cards went on top and how many on the bottom.
pub(super) fn split<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &mut Resolution<'_, L>,
    player: Seat,
    mut left: Bitboard<L::Slot>,
) -> Result<(L::Count, u32), Stop> {
    let scry = Prompt::new(Purpose::Scry)
        .count(u16::try_from(game.state.unstacked(left).count()).unwrap_or(u16::MAX))
        .places(prompt::Place::Bottom, prompt::Place::Top);
    let mut bottom = 0u32;
    while !left.is_empty() {
        let bottom_pick = scry
            .most(u16::try_from(game.state.unstacked(left).count()).unwrap_or(u16::MAX))
            .part(Part::First);
        let Some(slot) = choices::pick_or_end(game, resolution, player, left, bottom_pick)? else {
            break;
        };
        let s = &mut *game.state;
        let card = s
            .card_in(s.object_ref(slot), Library)
            .expect("a card selected from the library");
        s.reorder_library(card, Place::Bottom)?;
        left.remove(slot);
        bottom += 1;
    }
    let top = order_on_top(game, resolution, player, left, scry)?;
    Ok((top, bottom))
}

/// Asks for the cards still in the library from the top down, then puts them in that order.
pub(super) fn order_on_top<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &mut Resolution<'_, L>,
    player: Seat,
    mut left: Bitboard<L::Slot>,
    prompt: Prompt,
) -> Result<L::Count, Stop> {
    let mut order: L::Queue<L::Slot, 60> = Default::default();
    while game.state.unstacked(left).count() > 1 {
        let slot = choices::pick(game, resolution, player, left, prompt.part(Part::Second))?;
        left.remove(slot);
        order.push(slot)?;
    }
    if let Some(slot) = game.state.unstacked(left).sole() {
        order.push(slot)?;
    }
    for &slot in order.iter().rev() {
        let s = &mut *game.state;
        let card = s
            .card_in(s.object_ref(slot), Library)
            .expect("a card selected from the library");
        s.reorder_library(card, Place::Top)?;
    }
    let count = i64::try_from(order.len()).map_err(|_| Full::here())?;
    Ok(L::Count::try_from_i64(count).ok_or(Full::here())?)
}

/// `player` draws `cards` cards instead of scrying, by the ability `by` of a permanent, which is
/// recorded as applied while they are drawn, so that it does not replace again a scry that comes
/// instead of one of the draws (see CR 614.5).
#[cold]
#[inline(never)]
fn draw_instead<L: Layout>(
    game: &mut Game<'_, L>,
    player: Seat,
    cards: u32,
    by: amounts::AppliedBefore<L>,
) -> Result<(), Full> {
    let cards = L::Count::try_from_u64(u64::from(cards)).ok_or_else(Full::here)?;
    game.sink.applied.push(by)?;
    let done = drawing::draw(game, player, cards);
    game.sink.applied.pop();
    done
}

/// [`Effect::Scry`](vellum_card::Effect::Scry): "[Player] scries [count]." The outcome is the
/// number of cards looked at.
pub(crate) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
    count: Amount,
) -> Result<Outcome<L>, Stop> {
    let count = run.scene().count_amount(count)?;
    let mut looked = 0;
    for player in run.in_turn_order(players) {
        let (game, resolution) = run.resolving();
        looked += scry(game, resolution, player, count)?;
    }
    Ok(Outcome::of(Bitboard::EMPTY, looked)?)
}
