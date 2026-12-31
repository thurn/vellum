//! Cards that a player puts from their hand into their library: some on top in any order, or any
//! number on the bottom.
//!
//! Implements: none. The library module declares the order in which the cards go.

use vellum_card::{Amount, Players, prompt};
use vellum_kernel::reference::Library;

use crate::bitboard::Bitboard;
use crate::card::{Part, Prompt, Purpose, Stop};
use crate::fixed::Full;
use crate::game::Game;
use crate::ids::Seat;
use crate::interpret::{Outcome, Run, choices};
use crate::layout::{Layout, Queue};
use crate::replacement::event::{self, Entry, Reason};
use crate::resolution::Resolution;
use crate::state::{Zone, ZoneKey};
use crate::zone::Place;

/// `player` puts `n` cards from their hand on top of their library in any order, or their
/// whole hand if it has fewer
/// ([CR 401.4](https://yawgatog.com/resources/magic-rules/#R4014)): "If an effect puts two or
/// more cards in a specific position in a library at the same time, the owner of those cards
/// may arrange them in any order." One pick for each, each card going on top of the one
/// before, so the last picked is the top card: the first part of a split alone
/// ([`choices`]). The cards stay in the hand until the last is picked, then go to the
/// library at once, in the order picked. Returns the cards, in the library.
pub fn put_back<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &mut Resolution<'_, L>,
    player: Seat,
    n: u32,
) -> Result<Bitboard<L::Slot>, Stop> {
    let hand = game
        .state
        .only_cards(game.state.zone(ZoneKey::Of(player, Zone::Hand)));
    let mut put = Bitboard::EMPTY;
    let mut order: L::Queue<L::Slot, 64> = Default::default();
    let limit = n.min(game.state.unstacked(hand).count());
    for left in (1..=limit).rev() {
        if (hand & !put).is_empty() {
            break;
        }
        let put_back = Prompt::new(Purpose::PutBack)
            .most(u16::try_from(left).unwrap_or(u16::MAX))
            .places(prompt::Place::OnTop, prompt::Place::None)
            .part(Part::First);
        let card = choices::pick(game, resolution, player, hand & !put, put_back)?;
        put.insert(card);
        order.push(card)?;
    }
    move_hand_cards_in_order(game, put, order.as_slice(), Place::Top)?;
    Ok(put)
}

/// The first part of a split takes as many cards as the player chooses
/// (see [CR 608.2d]): "the player announces these while applying the effect."
/// All chosen cards move together, each going below the one picked before it
/// ([CR 401.4]): "the owner of those cards may arrange them in any order."
///
/// [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
/// [CR 401.4]: https://yawgatog.com/resources/magic-rules/#R4014
fn put_any_on_bottom<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &mut Resolution<'_, L>,
    player: Seat,
) -> Result<Bitboard<L::Slot>, Stop> {
    let mut left = game
        .state
        .only_cards(game.state.zone(ZoneKey::Of(player, Zone::Hand)));
    let prompt = Prompt::new(Purpose::PutBack)
        .places(prompt::Place::Bottom, prompt::Place::None)
        .part(Part::First);
    let mut put = Bitboard::EMPTY;
    let mut order: L::Queue<L::Slot, 64> = Default::default();
    while !left.is_empty() {
        let Some(slot) = choices::pick_or_end(game, resolution, player, left, prompt)? else {
            break;
        };
        left.remove(slot);
        put.insert(slot);
        order.push(slot)?;
    }
    if !put.is_empty() {
        move_hand_cards_in_order(game, put, order.as_slice(), Place::Bottom)?;
    }
    Ok(put)
}

/// Moves the cards in one event (see [`event::move_batch`]). The batch lands in game
/// order, then each arrived card goes above or below the ones picked before it
/// ([CR 401.4]): "That library's owner doesn't reveal the order in which the cards go into
/// the library."
///
/// [CR 401.4]: https://yawgatog.com/resources/magic-rules/#R4014
fn move_hand_cards_in_order<L: Layout>(
    game: &mut Game<'_, L>,
    cards: Bitboard<L::Slot>,
    order: &[L::Slot],
    place: Place,
) -> Result<(), Full> {
    event::move_batch_to(
        game.state,
        game.table,
        game.sink,
        cards,
        Zone::Library,
        place,
        Reason::Effect,
        Entry::default(),
    )?;
    let state = &mut *game.state;
    for &slot in order {
        if let Some(card) = state.card_in(state.object_ref(slot), Library) {
            state.reorder_library(card, place)?;
        }
    }
    Ok(())
}

/// [`Effect::PutBack`](vellum_card::Effect::PutBack): "[Player] puts [count] cards from their
/// hand on top of their library in any order" (CR 401.4). The outcome is the cards put
/// there.
pub(crate) fn put_back_instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
    count: Amount,
) -> Result<Outcome<L>, Stop> {
    let count = run.scene().count_amount(count)?;
    let mut put = Bitboard::EMPTY;
    for player in run.in_turn_order(players) {
        let (game, resolution) = run.resolving();
        put |= put_back(game, resolution, player, count)?;
    }
    Ok(Outcome::acted_on(run.state(), put))
}

/// [`Effect::PutAnyOnBottom`](vellum_card::Effect::PutAnyOnBottom): the outcome counts
/// the cards that reached the library, including zero when the player keeps their hand.
#[cold]
pub(crate) fn put_any_on_bottom_instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
) -> Result<Outcome<L>, Stop> {
    let mut outcome = Outcome::NOTHING;
    for player in run.in_turn_order(players) {
        let (game, resolution) = run.resolving();
        let put = put_any_on_bottom(game, resolution, player)?;
        outcome = outcome.with(run.now_in(put, Zone::Library))?;
    }
    Ok(outcome)
}
