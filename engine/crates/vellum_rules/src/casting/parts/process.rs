//! The costs that put cards from exile into their owners' graveyards, cards opponents own
//! ([`crate::card::CostPart::process`]) or a card exiled with the object the cost is on
//! ([`crate::card::CostPart::exiled_with_this_to_graveyard`]): the cards that can pay them, the pile
//! that a face-down one stands for, and their move.
//!
//! Implements: CR 406.4
//!
//! Players call the first of them processing. Its cards are no targets: the player paying chooses them as they
//! pay (see CR 601.2h), for a spell, for an ability, as an effect offers it
//! ([`crate::casting::payment`]) or as a permanent enters ([`crate::replacement`]). [CR 406.4](https://yawgatog.com/resources/magic-rules/#R4064): "Face-down
//! cards in exile should be kept in separate piles based on when they were exiled and how they
//! were exiled. If a player is instructed to choose an exiled card, the player may choose a
//! specific face-down card only if the player is allowed to look at that card. Otherwise, they may
//! choose a pile of face-down exiled cards, and then a card is chosen at random from within that
//! pile."

use crate::bitboard::Bitboard;
use crate::card::CostAction;
use crate::fixed::Full;
use crate::game::Game;
use crate::ids::Seat;
use crate::layout::{Layout, Queue as _};
use crate::replacement::event::{Reason, Sink};
use crate::state::{State, Zone, ZoneKey};
use crate::table::GameTable;

/// The cards in exile that `player`'s opponents own, whatever exiled them and whichever way up
/// they lie, but for `itself`, the card the cost is on: `player` may cast a spell that an opponent
/// owns from exile, and it is on the stack by the time its cost is paid (see CR 601.2a). A token
/// that was exiled is no card (see CR 111.6).
#[cold]
#[inline(never)]
pub(crate) fn candidates<L: Layout>(
    s: &State<L>,
    player: Seat,
    itself: Option<L::Slot>,
) -> Bitboard<L::Slot> {
    (s.opponents_of(player).in_seat_order())
        .fold(Bitboard::EMPTY, |all, owner| {
            all | s.zone(ZoneKey::Of(owner, Zone::Exile))
        })
        .filter(|slot| Some(slot) != itself && s.card_behind(slot).is_some())
}

/// The cards in exile that an ability of the object in `source` exiled, whoever owns them (see CR
/// 607.2a), for a cost of that object that puts one into its owner's graveyard. A token exiled with
/// it is no card (see CR 111.6).
#[cold]
#[inline(never)]
pub(crate) fn exiled_with<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    source: L::Slot,
) -> Bitboard<L::Slot> {
    s.only_cards(s.exiled_with(t, s.object_ref(source)))
}

/// Pays with `picked`, one of the cards exiled with the source of the ability on top of the stack
/// ([`exiled_with`]), and records it for the ability's effect to read
/// ([`vellum_card::Objects::Paid`]). It is recorded where it went, as the new object it is there (see
/// CR 400.7j): a face-down card has no name until it is turned face up as it leaves exile, and a
/// pick of a pile is a random card of it until then ([`pay_among`]).
#[cold]
#[inline(never)]
pub(super) fn pay_exiled_with<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    player: Seat,
    picked: Bitboard<L::Slot>,
) -> Result<(), Full> {
    let action = CostAction::PutExiledWithThis;
    let able = exiled_with(s, t, super::itself(super::top(s)));
    let moved = pay_among(&mut Game::new(s, t, sink), player, picked, able)?;
    if super::keeps_paid(t, super::top(s), action, None) {
        super::record_paid(s, t, sink, action, moved)?;
    }
    Ok(())
}

/// Those of `able`, cards that can pay, which the player is offered with `left` still to pick:
/// one of each set of interchangeable cards, and of the cards in a pile the player may not look
/// at, as many as they could still take from it. So a cost of one offers one card for each such
/// pile, and picking it picks the pile. Where all of `able` will be taken, only the first of them is
/// offered, so that each is picked without a question.
#[cold]
#[inline(never)]
pub(crate) fn offered<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    able: Bitboard<L::Slot>,
    left: u8,
) -> Result<Bitboard<L::Slot>, Full> {
    if s.unstacked(able).count() <= u32::from(left) {
        let ordered = s.in_game_order(t, able)?;
        return Ok((ordered.iter().take(1).copied()).collect());
    }
    let mut hidden = able.filter(|slot| stands_for_a_pile(s, player, slot));
    let mut offered = crate::engine::collapse(s, able & !hidden);
    while let Some(first) = hidden.min(|slot| slot) {
        let mut pile = s.exiled_face_down_with(first) & hidden;
        hidden &= !pile;
        for _ in 0..left {
            let Some(slot) = pile.min(|slot| slot) else {
                break;
            };
            pile.remove(slot);
            offered.insert(slot);
        }
    }
    Ok(offered)
}

/// [`pay_among`] of every card that could pay ([`candidates`]).
#[cold]
#[inline(never)]
pub(super) fn pay<L: Layout>(
    game: &mut Game<'_, L>,
    player: Seat,
    picked: Bitboard<L::Slot>,
) -> Result<(), Full> {
    let able = candidates(&*game.state, player, None);
    pay_among(game, player, picked, able).map(|_| ())
}

/// Puts the cards `picked`, some of `able`, into their owners' graveyards together, once each pick
/// of a face-down card has become a random card of its pile among `able`. The result is the cards
/// that moved.
///
/// The random cards are found only here, as the part is paid ([CR 406.4]): "If choosing such a
/// card is part of casting a spell or activating an ability, the chosen card isn't revealed until
/// after that cost is fully paid." So a player who takes the cast back while choosing has learned
/// nothing. Every card is settled before any moves, and one that a replacement keeps in exile is a
/// new object there that pays for nothing more (see [CR 406.7]): "If an object in the exile zone
/// becomes exiled, it doesn't change zones, but it becomes a new object that has just been
/// exiled."
///
/// [CR 406.4]: https://yawgatog.com/resources/magic-rules/#R4064
/// [CR 406.7]: https://yawgatog.com/resources/magic-rules/#R4067
#[cold]
#[inline(never)]
pub(crate) fn pay_among<L: Layout>(
    game: &mut Game<'_, L>,
    player: Seat,
    picked: Bitboard<L::Slot>,
    able: Bitboard<L::Slot>,
) -> Result<Bitboard<L::Slot>, Full> {
    let s = &*game.state;
    let hidden = picked.filter(|slot| stands_for_a_pile(s, player, slot));
    let mut cards = picked & !hidden;
    let hidden = s.in_game_order(game.table, hidden)?;
    for &pick in hidden.as_slice() {
        let s = &*game.state;
        let pile = (s.exiled_face_down_with(pick) & able & !cards)
            .filter(|slot| s.object(slot).face().is_face_down());
        cards.insert(crate::chance::pick_at_random(
            game.state, game.table, game.sink, pile,
        )?);
    }
    // See CR 400.3: "it goes to its owner's corresponding zone."
    crate::zones::move_all(game, cards, Zone::Graveyard, Reason::Effect)?;
    Ok(cards)
}

/// Whether the exiled card in `slot` lies face down and `player` may not look at it, so that
/// picking it picks its pile.
fn stands_for_a_pile<L: Layout>(s: &State<L>, player: Seat, slot: L::Slot) -> bool {
    s.object(slot).face().is_face_down() && !s.knows(player, slot)
}
