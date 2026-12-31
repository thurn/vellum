//! Manifest (see [CR 701.40](https://yawgatog.com/resources/magic-rules/#R70140)) and cloak
//! (see [CR 701.58](https://yawgatog.com/resources/magic-rules/#R70158)). Turning a manifested
//! or cloaked permanent face up is a special action, in [`crate::objects::face_down`].
//!
//! Implements: CR 701.40a, CR 701.40e, CR 701.40f, CR 701.58a, CR 701.58e, CR 708.3, CR 708.5

use vellum_card::{FaceDownWay, Manifest, Objects};

use crate::bitboard::Bitboard;
use crate::card::{FaceIx, Stop};
use crate::fixed::Full;
use crate::game::Game;
use crate::ids::Seat;
use crate::interpret::{Outcome, Run};
use crate::layout::{Layout, Queue, Table};
use crate::replacement::event::{self, Entry, Reason};
use crate::state::{Memo, RuleKind, Zone};
use crate::zones::library;

/// The cards that can enter with the face-down face `down` under any source-zone restriction ([CR 701.40f]):
/// "If an effect instructs a player to manifest a card and a rule or effect prohibits the
/// face-down object from entering the battlefield, that card isn’t manifested."
///
/// [CR 701.40f]: https://yawgatog.com/resources/magic-rules/#R70140f
pub(super) fn allowed<L: Layout>(
    game: &mut Game<'_, L>,
    cards: Bitboard<L::Slot>,
    player: Seat,
    down: FaceIx,
) -> Result<Bitboard<L::Slot>, Full> {
    if game.table.rules_of(RuleKind::CantEnterFromZone).is_empty() {
        return Ok(cards);
    }

    let mut allowed = Bitboard::EMPTY;
    for &card in game.state.in_game_order(game.table, cards)?.iter() {
        let from = game.state.object(card).zone();
        if !crate::continuous::rule_change::prohibits_entry_move(
            game.state,
            game.table,
            card,
            from,
            Some(player),
            down,
        ) {
            allowed.insert(card);
        }
    }
    Ok(allowed)
}

/// Manifests or cloaks (`way`) the card in `card` for `player`, from whatever zone it is in
/// ([CR 701.40a](https://yawgatog.com/resources/magic-rules/#R70140a)): "To manifest a card,
/// turn it face down. It becomes a 2/2 face-down creature card with no text, no name, no
/// subtypes, and no mana cost. Put that card onto the battlefield face down." A cloaked card
/// also has ward {2} ([CR 701.58a](https://yawgatog.com/resources/magic-rules/#R70158a)): "It
/// becomes a 2/2 face-down creature card with ward {2}, no name, no subtypes, and no mana
/// cost." Its face is [`FaceDownWay::face`].
///
/// With `remember`, the permanent remembers it was manifested ([`Memo::Manifested`]), which
/// lets it be turned face up for its mana cost. Manifest dread passes `false`: its permanent
/// is told from a morph by having no [`Memo::Morphed`] (`State::manifested`), so the games
/// that already played it keep the states they had.
///
/// It is turned face down before it enters
/// ([CR 708.3](https://yawgatog.com/resources/magic-rules/#R7083)): "Objects that are put onto
/// the battlefield face down are turned face down before they enter the battlefield, so the
/// permanent's enters-the-battlefield abilities won't trigger (if triggered) or have any effect
/// (if static)." So it enters with [`FaceIx::DOWN`] up, and its own replacement and enters
/// abilities never apply.
///
/// The battlefield is a public zone, but a face-down card isn't seen
/// (see [CR 400.2](https://yawgatog.com/resources/magic-rules/#R4002)): "Public zones are zones in
/// which all players can see the cards' faces, except for those cards that some rule or effect
/// specifically allow to be face down." Its controller may look at it (CR 708.5), as may
/// whoever controls that player (see [CR 724.4]). If information would be visible to
/// the controlled player, "it's visible to both that player and the controller of the player."
/// Other players know it only if they already did, and not when it came from a hand
/// ([`manifest_together`]). A card a replacement effect put somewhere else instead stays known
/// to whoever saw it go there.
///
/// [CR 724.4]: https://yawgatog.com/resources/magic-rules/#R7244
pub fn manifest<L: Layout>(
    game: &mut Game<'_, L>,
    card: L::Slot,
    player: Seat,
    way: FaceDownWay,
    remember: bool,
) -> Result<(), Full> {
    manifest_together(game, Bitboard::single(card), player, way, false)?;
    let s = &mut *game.state;
    let object = s.object(card);
    if remember && object.zone() == Zone::Battlefield && object.face().is_face_down() {
        s.remember(card, Memo::Manifested)?;
    }
    Ok(())
}

/// [`manifest`] of several `cards` that enter at once, as those of one pile do, each without
/// [`Memo::Manifested`]. With `tapped` they enter tapped.
///
/// A card from a hand takes with it what the other players knew of the cards in that hand: they
/// see how many of its cards were put onto the battlefield, not which
/// ([`State::hide_choice_from_hand`](crate::state::State::hide_choice_from_hand), see CR 402.3).
pub(super) fn manifest_together<L: Layout>(
    game: &mut Game<'_, L>,
    cards: Bitboard<L::Slot>,
    player: Seat,
    way: FaceDownWay,
    tapped: bool,
) -> Result<(), Full> {
    let s = &mut *game.state;
    // The cards each player already knew.
    let knew: L::PerPlayer<Bitboard<L::Slot>> =
        Table::from_fn(|player| cards.filter(|card| s.knows(Seat::ALL[player], card)));
    let from_hand = cards.filter(|card| s.object(card).zone() == Zone::Hand);
    let entry = Entry {
        controller: Some(player),
        face: way.face(),
        tapped,
        ..Entry::default()
    };
    event::move_batch_by(
        s,
        game.table,
        game.sink,
        player,
        cards,
        Zone::Battlefield,
        Reason::Effect,
        entry,
    )?;
    // A replacement effect may have put it elsewhere, such as exile ("if a nontoken creature
    // would enter and it wasn't cast, exile it instead"): then it is no face-down permanent,
    // and every player saw it go to a public zone.
    let entered = cards.filter(|card| {
        let o = s.object(card);
        o.zone() == Zone::Battlefield && o.face().is_face_down()
    });
    let sharer = s.sharer(player);
    // Each player forgets independently, so the order makes no difference.
    for p in s
        .players()
        .filter(|p| p != player && Some(p) != sharer)
        .in_seat_order()
    {
        let unseen = entered.filter(|card| !knew[p.index()].contains(card));
        unseen.one_per_stack().fold(&mut *s, |s, card| {
            s.forget(p, card);
            s
        });
    }
    let hidden = entered & from_hand;
    if !hidden.is_empty() {
        hidden.one_per_stack().fold(&mut *s, |s, card| {
            s.hide_choice_from_hand(card);
            s
        });
        s.look(game.sink, player, hidden);
    }
    Ok(())
}

/// `player` manifests or cloaks each of `cards`, one at a time, those of a library from its top
/// down ([CR 701.58e]): "If an effect instructs a player to cloak multiple cards from a single
/// library, those cards are cloaked one at a time." A card that a rule keeps off the battlefield
/// stays where it is ([`allowed`]). Returns the cards turned face down.
///
/// Cards that are neither manifested nor cloaked ([`FaceDownWay::enter_together`]) enter at the
/// same time, and each remembers that an effect turned it face down
/// ([`Memo::TurnedFaceDown`]), so it can't be turned face up for its mana cost.
///
/// [CR 701.58e]: https://yawgatog.com/resources/magic-rules/#R70158e
pub(crate) fn manifest_each<L: Layout>(
    game: &mut Game<'_, L>,
    cards: Bitboard<L::Slot>,
    player: Seat,
    way: FaceDownWay,
) -> Result<Bitboard<L::Slot>, Full> {
    let cards = allowed(game, cards, player, way.face())?;
    if way.enter_together() {
        manifest_together(game, cards, player, way, false)?;
        for &card in game.state.in_game_order(game.table, cards)?.iter() {
            let object = game.state.object(card);
            if object.zone() == Zone::Battlefield && object.face().is_face_down() {
                game.state.remember(card, Memo::TurnedFaceDown)?;
            }
        }
        return Ok(cards);
    }
    for &card in game.state.in_game_order(game.table, cards)?.iter() {
        manifest(game, card, player, way, true)?;
    }
    Ok(cards)
}

/// [`vellum_card::Effect::Manifest`]: "[player] manifests [cards]" or "cloaks [cards]", or puts
/// them face down in a way that is no keyword action, all at once. The top
/// of a library is manifested one card at a time
/// ([CR 701.40e](https://yawgatog.com/resources/magic-rules/#R70140e)): "If an effect instructs
/// a player to manifest multiple cards from their library, those cards are manifested one at a
/// time." So the library's top is read again after each. A card that a rule keeps off the
/// battlefield (CR 701.40f) stays where it is, and so does every card under it. The outcome is
/// the permanents put onto the battlefield.
pub(crate) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    m: Manifest,
) -> Result<Outcome<L>, Stop> {
    let mut manifested = Bitboard::EMPTY;
    if let Objects::LibraryTop { players, count } = m.cards
        && !m.way.enter_together()
    {
        let count = run.scene().top_count(*count);
        let manifesters = run.scene().players(m.player);
        for owner in run.in_turn_order(*players) {
            let player = if manifesters.contains(owner) {
                owner
            } else {
                match manifesters.in_seat_order().next() {
                    Some(player) => player,
                    None => continue,
                }
            };
            for _ in 0..count {
                let (game, _) = run.resolving();
                let top = library::top(game.state, owner, 1);
                let Some(card) = game.state.unstacked(top).sole() else {
                    break;
                };
                if allowed(game, top, player, m.way.face())?.is_empty() {
                    break;
                }
                manifest(game, card, player, m.way, true)?;
                manifested.insert(card);
            }
        }
    } else {
        let cards = run.scene().objects(m.cards);
        let Some(player) = run.one(m.player) else {
            return Ok(Outcome::default());
        };
        let (game, _) = run.resolving();
        manifested = manifest_each(game, cards, player, m.way)?;
    }
    Ok(run.now_in(manifested, Zone::Battlefield))
}
