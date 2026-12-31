//! A search for exactly two cards with different names, which an opponent splits between the
//! searcher's hand and graveyard ([`vellum_card::Found::DifferentNamesOpponentSplitToHand`]).
//!
//! Implements: none. The enclosing module implements the rule on searching.

use vellum_card::{Players, prompt};

use crate::actions::reveal;
use crate::bitboard::Bitboard;
use crate::card::{Prompt, Purpose, Stop};
use crate::game::Game;
use crate::ids::Seat;
use crate::interpret::{Run, choices};
use crate::layout::{Layout, Queue as _};
use crate::replacement::event::Reason;
use crate::resolution::Resolution;
use crate::state::Zone;
use crate::zones;

/// Whether `a` and `b` have no name in common, and each has one
/// (see [CR 201.2b](https://yawgatog.com/resources/magic-rules/#R2012b)).
pub(super) fn differ<L: Layout>(game: &Game<'_, L>, a: L::Slot, b: L::Slot) -> bool {
    let names = game.state.copiable(a).names(game.table);
    a != b
        && !names
            .into_iter()
            .flatten()
            .any(|name| game.state.has_name(game.table, b, name))
}

/// The cards of `found` that have another beside them with a different name: the only ones
/// that can be the first of two.
#[cold]
#[inline(never)]
pub(super) fn pairable<L: Layout>(
    game: &Game<'_, L>,
    found: Bitboard<L::Slot>,
) -> Bitboard<L::Slot> {
    found.filter(|card| found.any(|other| differ(game, card, other)))
}

/// The second card, which the searcher must find once they have found `first`: "exactly two".
#[cold]
#[inline(never)]
pub(super) fn second<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &mut Resolution<'_, L>,
    player: Seat,
    found: Bitboard<L::Slot>,
    first: L::Slot,
    prompt: Prompt,
) -> Result<Bitboard<L::Slot>, Stop> {
    let others = found.filter(|other| differ(game, first, other));
    let second = choices::pick_up_to(game, resolution, player, others, 1, 1, prompt.most(1))?;
    Ok(Bitboard::single(first) | second)
}

/// "Reveal those cards. An opponent chooses one of them. Put the chosen card into your hand
/// and the other into your graveyard." With nothing found, nothing is revealed or moved.
#[cold]
#[inline(never)]
pub(super) fn opponent_splits<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Seat,
    cards: Bitboard<L::Slot>,
) -> Result<(), Stop> {
    if cards.is_empty() {
        return Ok(());
    }
    let order = run.in_game_order(cards)?;
    for &slot in order.iter() {
        reveal::reveal(run.game(), player, slot);
    }
    let chosen = match choices::choose_opponent(run, player, Players::EachOpponent)? {
        Some(chooser) => {
            let (game, resolution) = run.resolving();
            let prompt = Prompt::new(Purpose::Choose)
                .most(1)
                .places(prompt::Place::Hand, prompt::Place::Graveyard);
            choices::pick_up_to(game, resolution, chooser, cards, 1, 1, prompt)?
        }
        None => Bitboard::EMPTY,
    };
    for &slot in order.iter() {
        let to = if chosen.contains(slot) {
            Zone::Hand
        } else {
            Zone::Graveyard
        };
        let card = run.state().object_ref(slot);
        zones::move_to_by(run.game(), player, card, to, Reason::Effect)?;
    }
    Ok(())
}

/// The revealed cards remain in the library until the opponent finishes choosing
/// (see CR 608.2c): "The controller of the spell or ability follows its instructions
/// in the order written." With too few cards, do as much as possible (see CR 609.3).
#[cold]
pub(super) fn opponent_split<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Seat,
    cards: Bitboard<L::Slot>,
    count: u8,
    rest: prompt::Place,
) -> Result<(), Stop> {
    split_by(run, player, cards, count, rest, Players::EachOpponent)
}

/// [`opponent_split`], with the opponent among `choosers` choosing.
#[cold]
#[inline(never)]
pub(super) fn split_by<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Seat,
    cards: Bitboard<L::Slot>,
    count: u8,
    rest: prompt::Place,
    choosers: Players,
) -> Result<(), Stop> {
    for &slot in run.in_game_order(cards)?.iter() {
        reveal::reveal(run.game(), player, slot);
    }
    let chosen = if run.state().unstacked(cards).count() <= u32::from(count) {
        cards
    } else if let Some(chooser) = choices::choose_opponent(run, player, choosers)? {
        let (game, resolution) = run.resolving();
        let prompt = Prompt::new(Purpose::Choose)
            .most(u16::from(count))
            .places(prompt::Place::Graveyard, rest);
        choices::pick_up_to(
            game,
            resolution,
            chooser,
            cards,
            count.into(),
            count.into(),
            prompt,
        )?
    } else {
        Bitboard::EMPTY
    };
    zones::move_all_by(run.game(), player, chosen, Zone::Graveyard, Reason::Effect)?;
    if rest == prompt::Place::Hand {
        for &slot in run.in_game_order(cards & !chosen)?.iter() {
            let card = run.state().object_ref(slot);
            zones::move_to_by(run.game(), player, card, Zone::Hand, Reason::Effect)?;
        }
    } else {
        zones::put_onto_battlefield_tapped(run.game(), player, cards & !chosen)?;
    }
    Ok(())
}
