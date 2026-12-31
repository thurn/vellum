//! The instructions of a game played for ante ([`AnteEffect`]): anting an object, taking cards
//! back out of the ante zone, and giving a card another owner.
//!
//! Only [`crate::Large`] keeps an ante zone ([`State::KEEPS_ANTE`]), and no table deals a card
//! with these instructions but one for ante, so in [`crate::Small`] they compile to nothing.

use vellum_card::{AnteEffect, Objects, Players};

use crate::bitboard::Bitboard;
use crate::fixed::Full;
use crate::interpret::{Outcome, Run};
use crate::layout::{Layout, Queue as _};
use crate::replacement::event::Reason;
use crate::stack;
use crate::state::{State, Zone};
use crate::zones;

/// [`KeywordEffect::Ante`](vellum_card::KeywordEffect::Ante).
pub(super) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    effect: &AnteEffect,
) -> Result<Outcome<L>, Full> {
    if !State::<L>::KEEPS_ANTE {
        return Ok(Outcome::NOTHING);
    }
    match *effect {
        AnteEffect::Ante(objects) => ante(run, objects),
        AnteEffect::ReturnFromAnte { except } => return_from_ante(run, except),
        AnteEffect::BecomeOwner { player, cards } => become_owner(run, player, cards),
        AnteEffect::ExchangeWithLibraryTop(card) => exchange_with_library_top(run, card),
        AnteEffect::ExchangeOwnership { with, to } => exchange_ownership(run, with, to),
    }
}

/// Those of `objects` that can be anted ([CR 407.4]): "The owner of an object is the only player
/// who can ante that object." A card in a library is anted by the player whose library it is,
/// who owns it, and any other object by the player who carries out the instruction.
///
/// [CR 407.4]: https://yawgatog.com/resources/magic-rules/#R4074
pub(in crate::interpret) fn antable<L: Layout>(
    run: &Run<'_, '_, L>,
    objects: Objects,
) -> Bitboard<L::Slot> {
    if !State::<L>::KEEPS_ANTE {
        return Bitboard::EMPTY;
    }
    let (s, you) = (run.state(), run.you());
    run.elsewhere_than(objects, Zone::Ante).filter(|slot| {
        let object = s.object(slot);
        object.zone() == Zone::Library || object.owner() == Some(you)
    })
}

/// "Ante [objects]" ([CR 407.4]): "To ante an object is to put that object into the ante zone
/// from whichever zone it’s currently in." They move together, a spell among them leaving the
/// stack without resolving. The outcome is the cards that are in the ante zone.
///
/// [CR 407.4]: https://yawgatog.com/resources/magic-rules/#R4074
fn ante<L: Layout>(run: &mut Run<'_, '_, L>, objects: Objects) -> Result<Outcome<L>, Full> {
    let objects = antable(run, objects);
    if objects.is_empty() {
        return Ok(Outcome::NOTHING);
    }
    run.remember(objects)?;
    let found = run.with_piles(objects);
    let rest = stack::unstack(run.game(), objects, Zone::Ante)?;
    zones::move_all(run.game(), rest, Zone::Ante, Reason::Effect)?;
    Ok(run.now_in(found, Zone::Ante))
}

/// "Put all other cards you own from the ante into your graveyard": the cards in the ante zone
/// that the controller owns, but `except`. The outcome is the cards that left the ante zone,
/// wherever a replacement effect put them.
fn return_from_ante<L: Layout>(
    run: &mut Run<'_, '_, L>,
    except: Objects,
) -> Result<Outcome<L>, Full> {
    let kept = run.scene().objects(except);
    let (s, you) = (run.state(), run.you());
    let cards = (s.ante_zone() & !kept).filter(|slot| s.object(slot).owner() == Some(you));
    if cards.is_empty() {
        return Ok(Outcome::NOTHING);
    }
    run.remember(cards)?;
    zones::move_all(run.game(), cards, Zone::Graveyard, Reason::Effect)?;
    let s = run.state();
    let left = cards.filter(|slot| s.object(slot).zone() != Zone::Ante);
    Ok(Outcome::acted_on(s, left))
}

/// "[Player] owns [cards]": each of them that is a card has that player as its owner from now on,
/// in the zone where it is ([`State::set_card_owner`]). It is still the same object, and a
/// permanent keeps its controller. The outcome is those the player owns now, also one they owned
/// already.
fn become_owner<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Players,
    cards: Objects,
) -> Result<Outcome<L>, Full> {
    let cards = run.scene().objects(cards);
    let Some(owner) = run.one(player) else {
        return Ok(Outcome::NOTHING);
    };
    for &slot in run.in_game_order(cards)?.iter() {
        run.game().state.set_card_owner(slot, owner)?;
    }
    let s = run.state();
    let now_theirs = cards.filter(|slot| s.object(slot).owner() == Some(owner));
    Ok(Outcome::acted_on(s, now_theirs))
}

/// "Exchange that card with the top card of your library." The two change places with no event
/// ended between the moves. One that is not the controller's card in the ante zone, or an empty
/// library, leaves nothing to exchange (see [CR 701.12a]): "if the entire exchange can’t be
/// completed, no part of the exchange occurs." The outcome is both cards.
///
/// [CR 701.12a]: https://yawgatog.com/resources/magic-rules/#R70112a
fn exchange_with_library_top<L: Layout>(
    run: &mut Run<'_, '_, L>,
    card: Objects,
) -> Result<Outcome<L>, Full> {
    let (s, you) = (run.state(), run.you());
    let anted = (run.scene().objects(card) & s.ante_zone())
        .filter(|slot| s.object(slot).owner() == Some(you));
    let (Some(anted), Some(&top)) = (s.unstacked(anted).sole(), s.library(you).last()) else {
        return Ok(Outcome::NOTHING);
    };
    let (anted, top) = (Bitboard::single(anted), Bitboard::single(top));
    run.remember(anted | top)?;
    zones::move_all(run.game(), top, Zone::Ante, Reason::Effect)?;
    zones::move_all(run.game(), anted, Zone::Library, Reason::Effect)?;
    Ok(Outcome::acted_on(run.state(), anted | top))
}

/// "Exchange ownership of [with] and [this card]. Put [with] into your [`to`](Zone) and [this card]
/// from anywhere into that player's graveyard." Each card's owner becomes the other's
/// ([`State::set_card_owner`]) before either moves, so what replaces a move reads the new owners,
/// and each card goes to its new owner's zone (see [CR 400.3]). A token among the two, a card that
/// is nowhere in the game any more, or one owner for both leaves nothing to exchange (see
/// [CR 701.12a]): "if the entire exchange can’t be completed, no part of the exchange occurs." The
/// outcome is both cards.
///
/// [CR 400.3]: https://yawgatog.com/resources/magic-rules/#R4003
/// [CR 701.12a]: https://yawgatog.com/resources/magic-rules/#R70112a
fn exchange_ownership<L: Layout>(
    run: &mut Run<'_, '_, L>,
    with: Objects,
    to: Zone,
) -> Result<Outcome<L>, Full> {
    let (with, this) = (run.scene().sole(with), this_card(run));
    let s = run.state();
    let ours =
        (this.one_per_stack().sorted(|slot| slot).first()).and_then(|&slot| s.object(slot).owner());
    let (Some(with), Some(ours)) = (with, ours) else {
        return Ok(Outcome::NOTHING);
    };
    let Some(theirs) = (s.object(with).owner()).filter(|&theirs| theirs != ours) else {
        return Ok(Outcome::NOTHING);
    };
    if s.object(with).is_token() {
        return Ok(Outcome::NOTHING);
    }
    // A merged permanent is all its cards (see CR 731.3c).
    let with = run.with_piles(Bitboard::single(with));
    run.remember(with | this)?;
    for (cards, owner) in [(with, ours), (this, theirs)] {
        for &slot in run.in_game_order(cards)?.iter() {
            run.game().state.set_card_owner(slot, owner)?;
        }
    }
    let this = stack::unstack(run.game(), this, Zone::Graveyard)?;
    if to == Zone::Graveyard {
        zones::move_all(run.game(), with | this, to, Reason::Effect)?;
    } else {
        zones::move_all(run.game(), with, to, Reason::Effect)?;
        zones::move_all(run.game(), this, Zone::Graveyard, Reason::Effect)?;
    }
    Ok(Outcome::acted_on(run.state(), with | this))
}

/// The card that was the source of the resolving ability, in whatever zone it is now ("from
/// anywhere"), or every card of a merged one ([`State::followed_cards`]): nothing if the source was
/// a token. A card that has since become a part of another permanent can't be moved apart from it,
/// so it is left out.
fn this_card<L: Layout>(run: &Run<'_, '_, L>) -> Bitboard<L::Slot> {
    let Some(source) = run.resolution().entry.source() else {
        return Bitboard::EMPTY;
    };
    let s = run.state();
    if s.is_current(source) {
        let cards = run.with_piles(Bitboard::single(source.slot));
        return cards.filter(|slot| !s.object(slot).is_token());
    }
    (s.followed_cards(source)).filter(|slot| s.object(slot).zone() != Zone::Merged)
}
