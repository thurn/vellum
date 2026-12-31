//! Where a search's found cards go when that takes more than one move: one of several to
//! each place, by card type, or on top of the library after it is shuffled.
//!
//! Implements: none. Parts of the search of the parent module.

use vellum_card::{ByType, Condition, Filter, PutTo, prompt};

use crate::actions::{reveal, shuffle};
use crate::bitboard::Bitboard;
use crate::card::{Prompt, Purpose, Stop, Words};
use crate::casting::chosen_type;
use crate::filter::Evaluate;
use crate::fixed::Full;
use crate::game::Game;
use crate::ids::Seat;
use crate::interpret::{Outcome, Run, choices};
use crate::layout::{Layout, Queue};
use crate::replacement::event::{Event, Reason};
use crate::resolution::Resolution;
use crate::state::{Zone, ZoneKey};
use crate::zones;
use crate::zones::library;

/// [`Found::Split`]: "put one [first] and the other [rest]", as Cultivate's "put one onto the
/// battlefield tapped and the other into your hand". With two or more cards found, `player`
/// chooses the one that goes to `first` as the instruction is followed
/// (see [CR 608.2d](https://yawgatog.com/resources/magic-rules/#R6082d)): "the player
/// announces these while applying the effect." That card goes first, then the others. One card found
/// goes to `first`, as Cultivate's ruling says of a search that finds one land.
/// [`Found::SplitMany`] sends `count` cards to `first` in the same way, which enter together
/// when it is the battlefield. With no more found than that, there is nothing to choose.
#[cold]
#[inline(never)]
pub(super) fn split<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &mut Resolution<'_, L>,
    player: Seat,
    cards: Bitboard<L::Slot>,
    count: u8,
    (first, mut rest): (PutTo, PutTo),
) -> Result<(), Stop> {
    // "Reveal those cards" comes before they are divided (see CR 701.20a).
    if rest == (PutTo::Hand { reveal: true }) {
        for &slot in game.state.in_game_order(game.table, cards)?.iter() {
            reveal::reveal(game, player, slot);
        }
        rest = PutTo::Hand { reveal: false };
    }
    let to_first = if game.state.unstacked(cards).count() > u32::from(count) {
        let prompt = Prompt::new(Purpose::Choose)
            .most(count.into())
            .places(library::place_of(first), library::place_of(rest));
        let count = count.into();
        choices::pick_up_to(game, resolution, player, cards, count, count, prompt)?
    } else {
        cards
    };
    library::put_to(game, player, to_first, first)?;
    library::put_to(game, player, cards & !to_first, rest)?;
    Ok(())
}

/// [`Found::RevealToHandOrGraveyard`](vellum_card::Found::RevealToHandOrGraveyard): the card found
/// is revealed (see CR 701.20a), and then `player` says whether it goes to the hand
/// (see [CR 608.2d](https://yawgatog.com/resources/magic-rules/#R6082d)): "the player announces
/// these while applying the effect." A no is the graveyard. With no card found nothing is asked.
#[cold]
#[inline(never)]
pub(super) fn to_hand_or_graveyard<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &mut Resolution<'_, L>,
    player: Seat,
    card: Bitboard<L::Slot>,
) -> Result<(), Stop> {
    let Some(slot) = game.state.unstacked(card).sole() else {
        return Ok(());
    };
    reveal::reveal(game, player, slot);
    let ask = Prompt::new(Purpose::May).places(prompt::Place::Hand, prompt::Place::Graveyard);
    let to = if choices::yes_no(game, resolution, player, ask, card)? {
        PutTo::Hand { reveal: false }
    } else {
        PutTo::Graveyard
    };
    library::put_to(game, player, card, to)?;
    Ok(())
}

/// The selected cards are revealed if the instruction says so (CR 701.23e).
/// They stay in the library while the others are shuffled.
/// See [CR 701.24b]: "all the cards in that library except those are shuffled."
/// The player orders multiple picks themselves. See [CR 401.4]: "That library's
/// owner doesn't reveal the order in which the cards go into the library."
///
/// [CR 701.24b]: https://yawgatog.com/resources/magic-rules/#R70124b
/// [CR 401.4]: https://yawgatog.com/resources/magic-rules/#R4014
#[cold]
#[inline(never)]
pub(crate) fn shuffle_then_put_on_top<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &mut Resolution<'_, L>,
    player: Seat,
    cards: Bitboard<L::Slot>,
    reveal_by: Option<Seat>,
) -> Result<Bitboard<L::Slot>, Stop> {
    if let Some(searcher) = reveal_by {
        for &slot in game.state.in_game_order(game.table, cards)?.iter() {
            reveal::reveal(game, searcher, slot);
        }
    }
    if cards.is_empty() {
        shuffle::shuffle(game, player)?;
        return Ok(cards);
    }
    if game.state.unstacked(cards).count() > 1 {
        let prompt = Prompt::new(Purpose::Arrange).places(prompt::Place::Top, prompt::Place::Top);
        let mut unordered = cards;
        zones::library::order_on_top(game, resolution, player, &mut unordered, prompt, None)?;
    }
    let placed = game.state.shuffle_library_under(player, cards)?;
    shuffle::shuffled(game.state, game.table, game.sink, player)?;
    // Everyone can identify a single revealed card on top. For multiple cards,
    // only the ordering player knows which card is at each position (see CR 401.4).
    if reveal_by.is_some() && game.state.unstacked(placed).sole().is_some() {
        for viewer in game.state.players().without(player).in_seat_order() {
            game.state.look(game.sink, viewer, placed);
        }
    }
    // Emit from the bottom up, so each card lands above the ones already placed.
    let library = game.state.library(player);
    let start = library.len()
        - usize::try_from(game.state.unstacked(placed).count()).expect("library count fits usize");
    for &slot in &library[start..] {
        game.sink
            .note(Event::LibraryCardPlacedOnTop { player, slot });
    }
    Ok(placed)
}

/// [`Found::ByType`](vellum_card::Found::ByType): each card found is revealed
/// (see [CR 701.20a](https://yawgatog.com/resources/magic-rules/#R70120a)): "show that card
/// to all players for a brief time." Those with one of the card types go to the first place and the
/// others to the second (see CR 608.2c).
#[cold]
#[inline(never)]
pub(super) fn by_type<L: Layout>(
    game: &mut Game<'_, L>,
    player: Seat,
    cards: Bitboard<L::Slot>,
    places: &ByType,
) -> Result<(), Full> {
    let matching = Filter::Types(places.types);
    let mut fits = Bitboard::EMPTY;
    let order = game.state.in_game_order(game.table, cards)?;
    for &slot in order.iter() {
        reveal::reveal(game, player, slot);
        if matching.matches_x(game.state, game.table, slot, player, &Words::NONE, 0) {
            fits |= Bitboard::single(slot);
        }
    }
    library::put_to(game, player, fits, places.matching)?;
    library::put_to(game, player, cards & !fits, places.otherwise)
}

/// [`Found::EntersInsteadOfHandIf`](vellum_card::Found::EntersInsteadOfHandIf): the card found is
/// revealed (see CR 701.20a), and goes onto the battlefield if the condition holds and it passes the
/// filter in the library, or else to the hand. The filter reads the creature type chosen as the
/// spell was cast (see CR 607.2d). A card that something keeps from entering stays in the library,
/// which is then shuffled.
#[cold]
#[inline(never)]
pub(super) fn enters_instead_of_hand<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Seat,
    cards: Bitboard<L::Slot>,
    condition: &Condition,
    filter: &Filter,
) -> Result<(), Stop> {
    for slot in run.state().unstacked(cards).sorted(|slot| slot) {
        reveal::reveal(run.game(), player, slot);
    }
    let enters = if !cards.is_empty() && run.scene().try_holds(condition)? {
        let scene = run.scene();
        let chosen = chosen_type::of_spell(scene.s, scene.t, scene.source());
        let words = scene.words();
        cards.filter(|slot| filter.matches_x(scene.s, scene.t, slot, player, &words, chosen.into()))
    } else {
        Bitboard::EMPTY
    };
    zones::put_onto_battlefield_by(run.game(), player, enters)?;
    zones::move_all_by(
        run.game(),
        player,
        cards & !enters,
        Zone::Hand,
        Reason::Effect,
    )?;
    Ok(())
}

/// [`Found::ExileCounting`](vellum_card::Found::ExileCounting): the cards found are exiled,
/// the library is shuffled if it was searched, and the outcome counts those that left the
/// owner's `from` for exile, so the next instruction reads that number. A card that went
/// elsewhere instead was not exiled from that zone (see CR 608.2c).
#[cold]
#[inline(never)]
pub(super) fn exile_counting<L: Layout>(
    game: &mut Game<'_, L>,
    (searcher, owner): (Seat, Seat),
    shuffled: Option<Seat>,
    cards: Bitboard<L::Slot>,
    from: Zone,
) -> Result<Outcome<L>, Stop> {
    let left = cards & game.state.zone(ZoneKey::Of(owner, from));
    zones::move_all_by(game, searcher, cards, Zone::Exile, Reason::Effect)?;
    let exiled = left & game.state.in_zone(Zone::Exile);
    if let Some(library) = shuffled {
        shuffle::shuffle(game, library)?;
    }
    let number = Outcome::acted_on(game.state, exiled).number;
    Ok(Outcome::of_count(cards, number))
}
