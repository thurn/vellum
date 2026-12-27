//! The discarded cards their owners put on top of their libraries: "you may reveal that card and
//! put it on top of your library instead of putting it anywhere else"
//! ([`Rewrite::MayRevealToLibraryTop`]).
//!
//! Each is revealed before the batch moves. An owner who puts several there at once arranges them
//! unseen (see CR 401.4: "If an effect puts two or more cards in a specific position in a library
//! at the same time, the owner of those cards may arrange them in any order. That library's owner
//! doesn't reveal the order in which the cards go into the library."). They choose before the
//! move, because a question names cards by where they are in the state that waits for its answer
//! ([`crate::asking`]), and the cards are arranged after it, so no event of the move says the
//! order.
//!
//! A card that goes from a hand into a library is otherwise one that nobody else saw, so the move
//! has the other players forget it and what they knew of that hand ([`State::move_object`]). Here
//! they saw which card went, so they still know it, and the rest of the hand, afterwards.
//!
//! Implements: none. Reveals and arranges as `actions::reveal` and `zones::piles` do.
//!
//! [`Rewrite::MayRevealToLibraryTop`]: vellum_card::Rewrite::MayRevealToLibraryTop

use super::PreparedMove;
use crate::bitboard::Bitboard;
use crate::card::{Prompt, Purpose};
use crate::decision::{Decision, DecisionKind};
use crate::engine::collapse;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::replacement::event::Sink;
use crate::state::{State, Zone, ZoneKey};

/// What the batch does once its cards are in their libraries ([`settle`]).
pub(super) struct Topped<L: Layout> {
    /// The cards revealed, in the order they move.
    revealed: Vec<L::Slot>,
    arranged: Vec<Arranged<L>>,
    /// The cards each player knew that stay in the hands these cards leave.
    known: Vec<(Seat, Bitboard<L::Slot>)>,
}

/// The cards one owner puts on top of their library, and the order they chose.
struct Arranged<L: Layout> {
    owner: Seat,
    cards: Bitboard<L::Slot>,
    /// The cards from the lowest up, without the last, which is left on top.
    lowest_first: Vec<L::Slot>,
}

/// Has each owner of two or more of `topped`, in turn order, choose the order of theirs, and
/// reveals every card of `topped`. Read before the move, while each card is in its owner's hand.
/// A card that another replacement then sent elsewhere is revealed but not arranged.
#[cold]
#[inline(never)]
pub(super) fn reveal<L: Layout>(
    s: &mut State<L>,
    sink: &mut Sink<L>,
    topped: Bitboard<L::Slot>,
    moves: &[PreparedMove<L>],
) -> Result<Topped<L>, Full> {
    let mut arranged = Vec::new();
    let mut hands = Bitboard::EMPTY;
    for owner in s.players_in_turn_order(s.players()) {
        let mut cards = Bitboard::EMPTY;
        for &(slot, _, dest, ..) in moves {
            if dest == Zone::Library
                && topped.contains(slot)
                && s.object(slot).owner() == Some(owner)
            {
                cards.insert(slot);
            }
        }
        if !cards.is_empty() {
            hands |= s.zone(ZoneKey::Of(owner, Zone::Hand)) & !topped;
        }
        if cards.count() < 2 {
            continue;
        }
        let mut left = cards;
        let mut lowest_first = Vec::new();
        while left.count() > 1 {
            let question = Decision::objects(
                owner,
                DecisionKind::ChooseObject,
                collapse(s, left),
                Prompt::new(Purpose::PileOrder).most(1),
            );
            let answer = crate::replacement::answer(s, sink, &question)?;
            let lowest = (question.candidates.object(answer)).expect("a card offered to arrange");
            left.remove(lowest);
            lowest_first.push(lowest);
        }
        arranged.push(Arranged {
            owner,
            cards,
            lowest_first,
        });
    }
    let known = (s.seated().in_seat_order())
        .map(|player| (player, hands.filter(|slot| s.knows(player, slot))))
        .collect();
    let mut revealed = Vec::new();
    for &(slot, ..) in moves {
        if topped.contains(slot)
            && let Some(owner) = s.object(slot).owner()
        {
            s.reveal(sink, owner, slot);
            revealed.push(slot);
        }
    }
    Ok(Topped {
        revealed,
        arranged,
        known,
    })
}

/// Once the batch has moved, keeps known what the players saw, puts the cards of each owner of
/// several in the order that owner chose, and hides that order from the other players. In a library two cards trade slots by trading
/// identities ([`State::arrange_lowest`]), so a card still to place may be in another slot than
/// the one it was chosen in.
#[cold]
#[inline(never)]
pub(super) fn settle<L: Layout>(
    s: &mut State<L>,
    sink: &mut Sink<L>,
    topped: Topped<L>,
) -> Result<(), Full> {
    let Topped {
        revealed,
        arranged,
        known,
    } = topped;
    for slot in revealed {
        if s.object(slot).zone() == Zone::Library {
            s.show_to_all(sink, slot);
        }
    }
    for (player, cards) in known {
        let held = cards.filter(|slot| s.object(slot).zone() == Zone::Hand);
        s.look(sink, player, held);
    }
    for Arranged {
        owner,
        cards,
        mut lowest_first,
    } in arranged
    {
        s.hide_library_order(owner, cards);
        let mut left = cards;
        for i in 0..lowest_first.len() {
            let chosen = lowest_first[i];
            let lowest = s.arrange_lowest(chosen, left, owner)?;
            left.remove(lowest);
            for later in &mut lowest_first[i + 1..] {
                if *later == lowest {
                    *later = chosen;
                }
            }
        }
    }
    Ok(())
}
