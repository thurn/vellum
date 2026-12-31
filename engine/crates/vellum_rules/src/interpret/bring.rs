//! The instructions of [`vellum_card::Bring`]: a search that reaches outside the game, exiling
//! from a library until several cards match, X/X tokens that arrive tapped or attacking, an exile
//! until another permanent leaves, a hand exchanged for a library, and a card played from outside
//! the game.
//!
//! Implements: CR 701.12f

use core::cell::Cell;

use vellum_card::{
    Amount, Bring, Effect, Filter, Found, Place as Goes, Players, Prompt, Purpose, Zone as CardZone,
};

use crate::actions::{exile, search};
use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::filter::Evaluate;
use crate::interpret::{Outcome, Run, choices};
use crate::layout::{Layout, Queue};
use crate::objects::one_shot;
use crate::replacement::event::{Reason, Wanted};
use crate::state::{Zone, ZoneKey};
use crate::zone::Place;
use crate::zones::{self, library, outside, tokens};

/// Carries out an [`Effect::Bring`](vellum_card::Effect::Bring). Out of line: a game without a
/// card that does so never comes here.
#[cold]
#[inline(never)]
pub(crate) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    bring: Bring,
) -> Result<Outcome<L>, Stop> {
    match bring {
        Bring::SearchZonesOrOutside { filter } => zones_or_outside(run, filter),
        Bring::WishOrExile { filter } => outside::wish_or_exile(run, filter),
        Bring::WishTwoDifferentOpponentChooses => outside::wish_two_opponent_chooses(run),
        Bring::SearchOutsideSplit {
            filter,
            count,
            keep,
        } => search::outside_split(run, filter, count, keep),
        Bring::ExileUntilCastOne {
            player,
            filter,
            matches,
            cast,
        } => exile_until_cast_one(run, player, filter, matches, cast),
        Bring::ExileUntilToHand {
            player,
            hit,
            repeat_at,
        } => exile::until_to_hand_instruction(run, player, hit, repeat_at),
        Bring::PlayFromOutsideThisTurn => outside::play_this_turn(run),
        Bring::CastAnyNumberFromOutsideFree { filter } => {
            outside::cast_any_number_free(run, filter)
        }
        Bring::OpenAttractions { player, count } => {
            Ok(zones::attractions::open_instruction(run, player, count)?)
        }
        Bring::ExchangeHandAndLibrary(player) => exchange_hand_and_library(run, player),
        Bring::SizedTokensArriving(sized, arrival) => {
            tokens::create_sized_instruction(run, sized, *arrival)
        }
        Bring::SizedTokensOfChosen(sized) => tokens::create_sized_of_chosen(run, sized),
        Bring::TokenWithStats { token, from } => tokens::create_with_stats(run, token, from),
        Bring::TokenWithSizeArriving {
            token,
            power,
            toughness,
            arrival,
        } => tokens::create_with_size(run, token, (*power, *toughness), *arrival),
        Bring::ReturnCountedByType { put, only } => {
            let wanted = |kind| {
                (only.iter().find(|&&(of, _)| of == kind))
                    .map_or(Wanted::Anything, |&(_, types)| Wanted::Types(types))
            };
            zones::put_onto(run, put, None, Some(&wanted))
        }
        Bring::ReturnCountedByFilter { put, only } => {
            let words = run.scene().words();
            let wanted = |kind| {
                (only.iter().find(|&&(of, _)| of == kind))
                    .map_or(Wanted::Anything, |&(_, filter)| Wanted::by(filter, &words))
            };
            zones::put_onto(run, put, None, Some(&wanted))
        }
        Bring::ExileNoting(objects) => Ok(exile::noting_instruction(run, objects)?),
        Bring::ReturnNoted(put) => Ok(zones::return_noted(run, put)?),
        Bring::PutBlocking { put, attacker } => zones::blocking::put(run, put, attacker),
        Bring::CopiesBlocking(player, attackers) => {
            zones::blocking::create_copies(run, player, attackers)
        }
        Bring::IntoCommandZone(objects) => Ok(zones::put_instruction(
            run,
            objects,
            Zone::Command,
            Place::Top,
        )?),
        Bring::ExileUntilLeaves { objects, anchor } => Ok(
            one_shot::exile_until_leaves_instruction(run, objects, anchor)?,
        ),
    }
}

/// "Exchange your hand and library" ([CR 701.12f]): "If a spell or ability instructs a player to
/// simply exchange two zones, and one of the zones is empty, the cards in the zones are still
/// exchanged." The cards of both move together, and none of them is drawn. The cards that were the
/// hand are in no order that matters, since a shuffle follows.
///
/// [CR 701.12f]: https://yawgatog.com/resources/magic-rules/#R70112f
fn exchange_hand_and_library<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Players,
) -> Result<Outcome<L>, Stop> {
    let players = run.scene().players(player);
    for player in players.in_seat_order() {
        let game = run.game();
        let hand = game.state.zone(ZoneKey::Of(player, Zone::Hand));
        let library: Bitboard<L::Slot> = game.state.library_cards_from_top(player).collect();
        zones::move_all_by(game, player, library, Zone::Hand, Reason::Effect)?;
        zones::move_all_by(game, player, hand, Zone::Library, Reason::Effect)?;
    }
    Ok(Outcome::of(Bitboard::EMPTY, players.count())?)
}

/// "Search your library, graveyard, and/or outside the game for [a card] you own, reveal it,
/// and put it into your hand." A card outside the game is offered first, since taking one
/// searches no zone. A player who takes none says which of the two zones to search, and only a
/// library searched is shuffled (see CR 701.23).
fn zones_or_outside<L: Layout>(
    run: &mut Run<'_, '_, L>,
    filter: Filter,
) -> Result<Outcome<L>, Stop> {
    let taken = outside::wish(run, filter)?;
    if !taken.objects.is_empty() {
        return Ok(taken);
    }
    search::zones_instruction(
        run,
        Players::You,
        Players::You,
        &[CardZone::Library, CardZone::Graveyard],
        filter,
        Amount::Fixed(1),
        Found::RevealToHand,
        true,
    )
}

/// "Exile cards from the top of your library until you exile two [cards]. You may cast one of
/// those two cards without paying its mana cost. Put one of them into your hand. Then put the
/// other cards exiled this way on the bottom of your library in a random order."
///
/// Invasion of Alara's rulings: with one matching card, the player may cast it, and it goes to
/// their hand otherwise. With two and neither cast, the one not put into the hand stays in
/// exile, since it is not among "the other cards".
fn exile_until_cast_one<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Players,
    filter: Filter,
    matches: u8,
    cast: &'static Effect,
) -> Result<Outcome<L>, Stop> {
    let Some(player) = run.one(player) else {
        return Ok(Outcome::NOTHING);
    };
    let (game, resolving) = run.resolving();
    let words = resolving.words(game);
    let you = resolving.entry.controller();
    let x = vellum_kernel::UnsignedNumber::to_u32_saturating(resolving.entry.x);
    let passes = |game: &crate::game::Game<'_, L>, slot| {
        filter.matches_x(game.state, game.table, slot, you, &words, x)
    };
    let seen = Cell::new(0u8);
    let (cards, _) = exile::from_top_until(game, player, Reason::Exile, |game, slot| {
        if passes(game, slot) {
            seen.set(seen.get().saturating_add(1));
        }
        seen.get() >= matches
    })?;
    game.state.end_event();
    let mut hits = Bitboard::EMPTY;
    let mut others = Bitboard::EMPTY;
    let mut refs = <L as Layout>::Queue::<crate::state::ObjectRef<L>, 128>::default();
    for &card in cards.iter() {
        if !game.state.is_current(card) {
            continue;
        }
        if passes(game, card.slot) {
            hits.insert(card.slot);
            refs.push(card)?;
        } else {
            others.insert(card.slot);
        }
    }
    let others: Vec<_> = (cards.iter().copied())
        .filter(|card| others.contains(card.slot))
        .collect();
    if !hits.is_empty() {
        run.carry_out_after(Outcome::acted_on(run.state(), hits), cast)?;
        run.game().state.end_event();
        // A card that was cast is a new object (see CR 400.7), no longer one of those exiled.
        let (game, resolution) = run.resolving();
        let left: Bitboard<L::Slot> = (refs.iter().copied())
            .filter(|&card| game.state.is_current(card))
            .map(|card| card.slot)
            .collect();
        if !left.is_empty() {
            let slot = if let Some(slot) = game.state.each_token(left).sole() {
                slot
            } else {
                let prompt = Prompt::new(Purpose::Look).places(Goes::Hand, Goes::None);
                choices::pick(game, resolution, player, left, prompt)?
            };
            let card = game.state.object_ref(slot);
            zones::move_to_by(game, player, card, Zone::Hand, Reason::Effect)?;
            game.state.end_event();
        }
    }
    let game = run.game();
    let rest: Bitboard<L::Slot> = (others.into_iter())
        .filter(|&card| game.state.is_current(card))
        .map(|card| card.slot)
        .collect();
    library::put_on_bottom_in_random_order(game, player, rest)?;
    Ok(Outcome::NOTHING)
}
