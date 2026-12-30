//! "Its owner puts it on their choice of the top or bottom of their library", of one card or
//! of many at once.
//!
//! Implements: none. The library's rules are CR 401, the parent module's.

use vellum_card::{Objects, Players, prompt};
use vellum_kernel::reference::Library;

use crate::bitboard::Bitboard;
use crate::card::{Prompt, Purpose, Stop};
use crate::ids::Seat;
use crate::interpret::choices;
use crate::interpret::{Outcome, Run};
use crate::layout::{Layout, Queue};
use crate::replacement::event::{self, Entry, Event, Reason};
use crate::state::Zone;
use crate::zone::Place;

/// [`LibraryPosition::TopOrBottom`](vellum_card::LibraryPosition::TopOrBottom): "Its owner puts it on their choice of the top or bottom
/// of their library." [`LibraryPosition::FromTopOrBottom`](vellum_card::LibraryPosition::FromTopOrBottom) offers the place `from_top` cards
/// down, 1 being the top itself, instead of the top.
///
/// Every choice is made before any card moves, the active player's first and then each other
/// player's in turn order (see CR 101.4: "the active player ... makes any choices required,
/// then the next player in turn order"). A yes is for the top. The cards then move in one
/// batch, and each owner orders the cards of each end
/// (see [CR 401.4](https://yawgatog.com/resources/magic-rules/#R4014)): "If an effect puts two
/// or more cards in a specific position in a library at the same time, the owner of those cards
/// may arrange them in any order. That library's owner doesn't reveal the order in which the
/// cards go into the library." A token is not ordered: it ceases to exist there.
///
/// A card put into a shared library has no owner there, so the player who was asked about it
/// before the move also orders it. A card in a shared graveyard has no owner to begin with, and
/// the player who performs the instruction is asked both instead. The outcome is the cards that
/// are in a library.
#[cold]
#[inline(never)]
pub(super) fn put<L: Layout>(
    run: &mut Run<'_, '_, L>,
    instruction: Objects,
    from_top: u8,
) -> Result<Outcome<L>, Stop> {
    let objects = run.scene().objects(instruction);
    let moving = run.elsewhere_than(instruction, Zone::Library);
    run.remember(objects)?;
    let mut top_or_bottom =
        Prompt::new(Purpose::TopOrBottom).places(prompt::Place::Top, prompt::Place::Bottom);
    // CR 401.7: with "fewer than N cards in it, the player puts that card on the bottom
    // of that library."
    let near = if from_top > 1 {
        top_or_bottom = top_or_bottom.count(u16::from(from_top));
        Place::UnderTop(from_top - 1)
    } else {
        Place::Top
    };
    let taker = run.taker();
    let owners = run.in_turn_order(Players::EachPlayer);
    let ordered = run.in_game_order(objects)?;
    let mut chose_near = Bitboard::EMPTY;
    // Who was asked about what, and every card that the answer moves: a card entering a shared
    // library is nobody's any more.
    let mut asked = [Bitboard::<L::Slot>::EMPTY; Seat::MAX];
    let mut held = [Bitboard::<L::Slot>::EMPTY; Seat::MAX];
    for owner in owners.clone() {
        for &slot in ordered.iter() {
            if run.state().object(slot).owner().unwrap_or(taker) != owner {
                continue;
            }
            held[owner.index()] |= run.with_piles(Bitboard::single(slot));
            let (game, resolution) = run.resolving();
            asked[owner.index()].insert(slot);
            let about = Bitboard::single(slot);
            if choices::yes_no(game, resolution, owner, top_or_bottom, about)? {
                chose_near.insert(slot);
            }
        }
    }

    // The cards of a merged or melded permanent all go where its owner put it.
    let (mut nears, mut bottoms) = (Bitboard::EMPTY, Bitboard::EMPTY);
    for &slot in ordered.iter() {
        let pile = run.with_piles(Bitboard::single(slot));
        if chose_near.contains(slot) {
            nears |= pile;
        } else {
            bottoms |= pile;
        }
    }
    let ends = [(nears, near), (bottoms, Place::Bottom)];
    if !moving.is_empty() {
        let game = run.game();
        let rest = crate::stack::unstack(game, moving, Zone::Library)?;
        let to = if nears.is_empty() {
            Place::Bottom
        } else {
            near
        };
        let (zone, reason, entry) = (Zone::Library, Reason::Effect, Entry::default());
        let (s, t, sink) = (&mut *game.state, game.table, &mut *game.sink);
        event::move_batch_to_by(s, t, sink, taker, rest, zone, to, reason, entry)?;
    }
    for (cards, place) in ends {
        let game = run.game();
        for &slot in game.state.in_game_order(game.table, cards)?.iter() {
            let state = &mut *game.state;
            if let Some(card) = state.card_in(state.object_ref(slot), Library) {
                state.reorder_library(card, place)?;
            }
        }
    }
    for owner in owners.clone() {
        for (cards, place) in ends {
            let placed = run.now_in(cards, Zone::Library).objects;
            let (game, resolution) = run.resolving();
            let s = &*game.state;
            // One object needs no order here: the cards of a merged or melded permanent are
            // arranged by their own question once they have all moved (see CR 731.3a).
            let alone = ordered
                .iter()
                .filter(|&&slot| {
                    asked[owner.index()].contains(slot)
                        && chose_near.contains(slot) == (place != Place::Bottom)
                })
                .count()
                < 2;
            if alone {
                continue;
            }
            let theirs = placed.filter(|slot| {
                let object = s.object(slot);
                let mine = held[owner.index()].contains(slot);
                !object.is_token() && object.owner().map_or(mine, |now| now == owner)
            });
            super::in_any_order::arrange_in_place(game, resolution, owner, theirs, place)?;
        }
    }
    for owner in owners {
        for &slot in ordered.iter() {
            if asked[owner.index()].contains(slot) {
                run.game().sink.note(Event::TopOrBottom {
                    player: owner,
                    from_top: chose_near.contains(slot).then_some(from_top),
                });
            }
        }
    }
    let all = run.with_piles(objects);
    Ok(run.now_in(all, Zone::Library))
}
