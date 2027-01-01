//! A search of a library and of the cards outside the game for exactly so many cards with
//! different names, some of which an opponent chooses for the searcher to keep
//! ([`vellum_card::Bring::SearchOutsideSplit`]).
//!
//! Implements: none. The enclosing module implements the rule on searching.

use vellum_card::{CastTerms, Players, prompt};

use super::described::Described;
use super::two::differ;
use super::{searched, within};
use crate::actions::{reveal, shuffle};
use crate::bitboard::Bitboard;
use crate::card::{Prompt, Purpose, Stop};
use crate::casting::start::cast_during_resolution;
use crate::decision::{Decision, DecisionKind, Opt};
use crate::filter::Filter;
use crate::game::Game;
use crate::ids::Seat;
use crate::interpret::{Outcome, Run, choices};
use crate::layout::{Layout, Queue};
use crate::replacement::event::{self, Reason};
use crate::resolution::Resolution;
use crate::state::{Zone, ZoneKey};
use crate::table::Capability;
use crate::zone::Place;
use crate::zones;
use crate::zones::library;

/// "Search your library and/or outside the game for exactly [count] [filter] cards you own with
/// different names, then reveal those cards. An opponent chooses [keep] of them. Put the chosen
/// cards into your hand and shuffle the rest into your library."
///
/// The searcher alone sees the cards until the whole set is revealed. They may find nothing
/// ([CR 701.23b](https://yawgatog.com/resources/magic-rules/#R70123b)): "that player isn't
/// required to find some or all of those cards even if they're present in that zone." Having
/// found one, they find the rest, so only a card that the others can complete is offered. A
/// library searched is shuffled whether or not the set was found. A player who can't search
/// their library still searches outside the game, which is no zone (see [CR 400.11]): "Outside
/// the game is not a zone."
///
/// [CR 400.11]: https://yawgatog.com/resources/magic-rules/#R40011
#[cold]
#[inline(never)]
pub(crate) fn outside_split<L: Layout>(
    run: &mut Run<'_, '_, L>,
    filter: Filter,
    count: u8,
    keep: u8,
) -> Result<Outcome<L>, Stop> {
    let player = run.you();
    let (game, resolution) = run.resolving();
    let searches = !crate::continuous::rule_change::cant_search(game, player, player, player)?;
    // See CR 701.23f: a search may be replaced with a search of a portion of the library.
    let portion = if searches {
        crate::replacement::library_searched(game, player, player)?
    } else {
        None
    };
    let controlled = if searches {
        super::control::SearchControl::begin(game, player, player)?
    } else {
        None
    };
    let found = resolution.described_by(filter, |resolution| {
        find(game, resolution, player, filter, count, searches, portion)
    })?;
    let exiled = match controlled {
        Some(control) => control.finish_and_exile(game, resolution, player, found)?,
        None => false,
    };
    if searches {
        searched(game, player, player)?;
    }
    if exiled {
        game.state.withdraw_offered()?;
        shuffle::shuffle(game, player)?;
        return Ok(Outcome::NOTHING);
    }
    if game.state.unstacked(found).count() < u32::from(count) {
        game.state.withdraw_offered()?;
        if searches {
            shuffle::shuffle(game, player)?;
        }
        return Ok(Outcome::NOTHING);
    }
    let order = game.state.in_game_order(game.table, found)?;
    for &slot in order.iter() {
        reveal::reveal(game, player, slot);
    }
    let kept = match opponent(run, player)? {
        Some(chooser) => {
            let (game, resolution) = run.resolving();
            let n = u32::from(keep.min(count));
            let prompt = Prompt::new(Purpose::Choose)
                .most(u16::from(keep))
                .places(prompt::Place::Hand, prompt::Place::None);
            choices::pick_up_to(game, resolution, chooser, found, n, n, prompt)?
        }
        None => Bitboard::EMPTY,
    };
    let game = run.game();
    // The cards from outside the game, and whether each was chosen. Their offered objects go
    // before each enters the game as a new one.
    let outside: Vec<(L::Card, bool)> = (order.iter().copied())
        .filter(|&slot| game.state.object(slot).zone() == Zone::Outside)
        .map(|slot| (game.state.card_really_is(slot), kept.contains(slot)))
        .collect();
    let from_library: Vec<_> = (order.iter().copied())
        .filter(|&slot| kept.contains(slot) && game.state.object(slot).zone() == Zone::Library)
        .map(|slot| game.state.object_ref(slot))
        .collect();
    game.state.withdraw_offered()?;
    let mut hand = Bitboard::EMPTY;
    for card in from_library {
        hand.insert(card.slot);
        zones::move_to_by(game, player, card, Zone::Hand, Reason::Effect)?;
    }
    for (card, chosen) in outside {
        let Some(index) = (game.state.sideboard(game.table, player))
            .find(|&(_, other)| other == card)
            .map(|(index, _)| vellum_kernel::UnsignedNumber::to_u8_saturating(index))
        else {
            continue;
        };
        let Some(slot) = (game.state).prepare_sideboard_card(game.table, player, index)? else {
            continue;
        };
        if chosen {
            hand.insert(slot);
            reveal::reveal(game, player, slot);
            event::move_one(
                game.state,
                game.table,
                game.sink,
                slot,
                Zone::Hand,
                Reason::Effect,
            )?;
        } else {
            let card = game.state.object_ref(slot);
            library::put_into(game, player, card, Place::Top)?;
        }
    }
    shuffle::shuffle(game, player)?;
    Ok(Outcome::acted_on(game.state, hand))
}

/// The cards `player` finds: `count` of them with different names, or none. The library's are
/// looked at if `searches`, and so are those outside the game, unless another player controls
/// the searcher (see [CR 724.4]): "it's visible only to that player, not the controller of the
/// player."
///
/// [CR 724.4]: https://yawgatog.com/resources/magic-rules/#R7244
fn find<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &mut Resolution<'_, L>,
    player: Seat,
    filter: Filter,
    count: u8,
    searches: bool,
    portion: Option<Bitboard<L::Slot>>,
) -> Result<Bitboard<L::Slot>, Stop> {
    let words = resolution.words(game);
    let x = vellum_kernel::UnsignedNumber::to_u32_saturating(resolution.entry.x);
    let outside = if game.state.decider(player) == player {
        let table = game.table;
        let x = vellum_kernel::UnsignedNumber::to_u8_saturating(resolution.x());
        let accepts = |card| {
            crate::filter::matches_outside(&filter, table.def(card), player, &words, x.into())
        };
        (game.state).offer_from_sideboard(table, player, &accepts)?
    } else {
        Bitboard::EMPTY
    };
    let count = u32::from(count);
    let mut chosen = Bitboard::EMPTY;
    while game.state.unstacked(chosen).count() < count {
        let library = if searches {
            within(game.state.zone(ZoneKey::Of(player, Zone::Library)), portion)
        } else {
            Bitboard::EMPTY
        };
        zones::look_at(game, player, library);
        let words = resolution.words(game);
        let cards = Described::<L>::by_x(x).among(game, filter, library, player, &words) | outside;
        let left = (cards & !chosen).filter(|card| !chosen.any(|old| !differ(game, card, old)));
        let need = count - game.state.unstacked(chosen).count() - 1;
        let offered = left
            .filter(|card| completes(game, left.filter(|other| differ(game, card, other)), need));
        let must_find = !chosen.is_empty() && !offered.is_empty();
        // A cast is offered before the first card is found: its costs could move one already
        // found out of the library.
        let may_cast = chosen.is_empty() && game.table.can(Capability::CastWhileSearching);
        let pick = if searches && may_cast {
            let prompt = Prompt::new(Purpose::Search).most(1);
            choices::search_pick(
                game, resolution, player, offered, library, must_find, prompt,
            )?
        } else if offered.is_empty() {
            Opt::Done
        } else {
            let remaining =
                u16::try_from(count - game.state.unstacked(chosen).count()).unwrap_or(u16::MAX);
            let prompt = Prompt::new(Purpose::Search).most(remaining);
            let slot = if must_find {
                Some(choices::pick(game, resolution, player, offered, prompt)?)
            } else {
                choices::pick_or_end(game, resolution, player, offered, prompt)?
            };
            slot.map_or(Opt::Done, Opt::Object)
        };
        if let Opt::Object(slot) = pick {
            chosen.insert(slot);
        } else if let Opt::Cast { .. } = pick {
            cast_during_resolution(game, resolution, player, pick, CastTerms::PLAIN)?;
        } else {
            return Ok(Bitboard::EMPTY);
        }
    }
    Ok(chosen)
}

/// Whether `need` of `cards` have different names.
fn completes<L: Layout>(game: &Game<'_, L>, cards: Bitboard<L::Slot>, need: u32) -> bool {
    if need == 0 {
        return true;
    }
    let names = |slot| game.state.copiable(slot).names(game.table);
    let mut left = cards;
    while let Some(card) = left.min(|slot| slot) {
        left.remove(card);
        if completes(
            game,
            left.filter(|other| differ(game, card, other)),
            need - 1,
        ) {
            return true;
        }
        // A copy of a card that no set holds is in none either.
        left = left.filter(|other| names(other) != names(card));
    }
    false
}

/// The opponent who chooses among the revealed cards, whom the searcher picks of several.
fn opponent<L: Layout>(run: &mut Run<'_, '_, L>, player: Seat) -> Result<Option<Seat>, Stop> {
    let opponents: Vec<Seat> = (run.in_turn_order(Players::EachOpponent))
        .filter(|&other| other != player)
        .collect();
    if opponents.len() < 2 {
        return Ok(opponents.first().copied());
    }
    let mut list: L::Queue<Opt<L>, { crate::decision::OPTIONS }> = Default::default();
    for &other in &opponents {
        list.push(Opt::Player(other))?;
    }
    let (game, resolution) = run.resolving();
    let prompt = Prompt::new(Purpose::ChoosePlayer).most(1);
    let decision = Decision::options(player, DecisionKind::ChooseObject, list, prompt);
    let answer = resolution.answer(game, &decision)?;
    Ok(match decision.candidates.option(answer) {
        Some(Opt::Player(other)) => Some(other),
        _ => None,
    })
}
