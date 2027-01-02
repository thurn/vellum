//! Cards put into a library together at one end of it, in an order that a player chooses.
//!
//! Implements: none. The library module declares the order in which the cards go.

use vellum_card::{Objects, Players, prompt};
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
use crate::state::{State, Zone};
use crate::zone::Place;

/// Moves the cards to `place` in one batch. Each owner arranges their cards in turn order
/// ([CR 401.4](https://yawgatog.com/resources/magic-rules/#R4014)): "If an effect puts two or
/// more cards in a specific position in a library at the same time, the owner of those cards
/// may arrange them in any order. That library's owner doesn't reveal the order in which the
/// cards go into the library." A card put into a shared library has no owner there, so the
/// player whose card it was before the move arranges it; the player performing the instruction
/// arranges a card of that library that was nobody's already. Where the card names an `arranger`, that player orders every owner's cards
/// instead (see CR 101.1). The outcome is the cards in a library.
#[cold]
#[inline(never)]
pub(super) fn put_in_any_order<L: Layout>(
    run: &mut Run<'_, '_, L>,
    objects: Objects,
    place: Place,
    arranger: Option<Seat>,
) -> Result<Outcome<L>, Stop> {
    let all = run.scene().objects(objects);
    let moving = run.elsewhere_than(objects, Zone::Library);
    let taker = run.taker();
    let known = arranger.map(|player| (player, super::arranger::known(run, player, moving)));
    // Whose each card was: the move takes a card's owner away in a shared library.
    let mut held = [Bitboard::<L::Slot>::EMPTY; Seat::MAX];
    if arranger.is_none() {
        for owner in run.in_turn_order(Players::EachPlayer) {
            let s = run.state();
            held[owner.index()] = moving.filter(|slot| s.object(slot).owner() == Some(owner));
        }
    }
    let had_owner = held.iter().fold(Bitboard::EMPTY, |all, &cards| all | cards);
    if !moving.is_empty() {
        run.remember(moving)?;
        let game = run.game();
        let rest = crate::stack::unstack(game, moving, Zone::Library)?;
        let (to, reason, entry) = (Zone::Library, Reason::Effect, Entry::default());
        let (s, t, sink) = (&mut *game.state, game.table, &mut *game.sink);
        event::move_batch_to_by(s, t, sink, taker, rest, to, place, reason, entry)?;
    }
    if let Some((player, known)) = known {
        let game = run.game();
        game.state.look(game.sink, player, known);
    }
    let placed = run.now_in(all, Zone::Library);
    for owner in run.in_turn_order(Players::EachPlayer) {
        let (game, resolution) = run.resolving();
        let s = &*game.state;
        let theirs = placed.objects.filter(|slot| match s.object(slot).owner() {
            Some(now) => now == owner,
            None if had_owner.contains(slot) => held[owner.index()].contains(slot),
            None => owner == taker,
        });
        let player = arranger.unwrap_or(owner);
        arrange_in_place(game, resolution, player, theirs, place)?;
    }
    Ok(placed)
}

/// `owner` arranges `cards`, all in their library, at `place` (CR 401.4): one pick for each
/// card while the cards left are not all interchangeable (§7.2), from the top down. Each card
/// on the bottom goes under the ones picked before it, and each on top above the ones picked
/// after it. Every card is moved to `place` before the first pick, so that the cards being
/// arranged lie together there while their owner is asked. Cards that are all alike, or one
/// card, ask nothing, but are still moved to `place`: one already deep in the library goes
/// there too. The other players forget the cards' order first when there is one to hide.
pub(super) fn arrange_in_place<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &mut Resolution<'_, L>,
    owner: Seat,
    cards: Bitboard<L::Slot>,
    place: Place,
) -> Result<(), Stop> {
    // Tokens in a library cease to exist the next time state-based actions are checked
    // (see CR 704.5d), and a stacked token leaving the battlefield loses its multiplicity before
    // this runs, so only non-token cards are arranged.
    let cards = cards.filter(|slot| !game.state.object(slot).is_token());
    let alike = |s: &State<L>, cards| crate::engine::collapse(s, cards).one_per_stack().count() < 2;
    if !alike(game.state, cards) {
        game.state.hide_library_order(owner, cards);
    }
    // A card chosen from deep in the library goes to `place` with the rest before the owner
    // is asked, so that a prompt showing that end of the library shows exactly these cards.
    for &slot in game.state.in_game_order(game.table, cards)?.iter() {
        let state = &mut *game.state;
        if let Some(card) = state.card_in(state.object_ref(slot), Library) {
            state.reorder_library(card, place)?;
        }
    }
    let to = if place == Place::Bottom {
        prompt::Place::Bottom
    } else {
        prompt::Place::Top
    };
    let arrange = Prompt::new(Purpose::Arrange).places(to, to);
    let mut left = cards;
    // The owner orders only cards they know. Each pick offers one answer per group of
    // interchangeable cards (§7.2), which a card's identity decides. A card its owner doesn't
    // know would make the question depend on a hidden identity, and a search, which deals such
    // a card anew in each game it samples, would be asked with other answers there.
    debug_assert!(
        alike(game.state, left) || left.all(|slot| game.state.knows(owner, slot)),
        "{owner:?} is asked to order cards they don't know: {:?}",
        game.state
            .unstacked(left)
            .sorted(|slot| (slot, game.state.knows(owner, slot)))
    );
    let mut order: L::Queue<L::Slot, 64> = Default::default();
    while !alike(game.state, left) {
        let count = u16::try_from(game.state.unstacked(left).count()).unwrap_or(u16::MAX);
        let pick = arrange.count(count).part(Part::Second);
        let slot = choices::pick(game, resolution, owner, left, pick)?;
        left.remove(slot);
        order.push(slot)?;
    }
    for &slot in game.state.in_game_order(game.table, left)?.iter() {
        order.push(slot)?;
    }
    let state = &mut *game.state;
    let mut place_one = |slot: L::Slot| -> Result<(), Full> {
        match state.card_in(state.object_ref(slot), Library) {
            Some(card) => state.reorder_library(card, place),
            None => Ok(()),
        }
    };
    if place == Place::Bottom {
        order.iter().try_for_each(|&slot| place_one(slot))?;
    } else {
        order.iter().rev().try_for_each(|&slot| place_one(slot))?;
    }
    Ok(())
}
