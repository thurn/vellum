//! Search ([CR 701.23](https://yawgatog.com/resources/magic-rules/#R70123)).
//!
//! Implements: CR 701.23

use vellum_card::{Act, Amount, CastTerms, Found, Objects, Players, PutTo, prompt};

use crate::actions::{reveal, shuffle};
use crate::bitboard::Bitboard;
use crate::card::{Prompt, Purpose, Stop};
use crate::casting::start::cast_during_resolution;
use crate::decision::Opt;
use crate::filter::{Evaluate, Filter};
use crate::fixed::Full;
use crate::game::Game;
use crate::ids::{Seat, SlotId};
use crate::interpret::choices;
use crate::interpret::{Outcome, Run};
use crate::layout::{Layout, Queue};
use crate::replacement::event::{Event, EventKind, Reason};
use crate::resolution::Resolution;
use crate::state::{Zone, ZoneKey};
use crate::table::Capability;
use crate::zones;
use crate::zones::library;

/// `player` searches `owner`'s library for `n` cards that pass `filter`
/// ([CR 701.23a](https://yawgatog.com/resources/magic-rules/#R70123a)): "To search for a card
/// in a zone, look at all cards in that zone (even if it's a hidden zone) and find a card that
/// matches the given description." When `filter` states a quality (anything other than
/// [`Filter::Any`]), the player may find fewer or none
/// ([CR 701.23b](https://yawgatog.com/resources/magic-rules/#R70123b)): "If a player is
/// searching a hidden zone for cards with a stated quality, such as a card with a certain card
/// type or color, that player isn't required to find some or all of those cards even if they're
/// present in that zone." Otherwise the player must find as many cards as the library holds up
/// to `n`, and [`Opt::Done`](crate::decision::Opt::Done) is not offered while matching cards
/// remain. Returns the cards found, still in the library: the caller says where they go,
/// whether they are revealed
/// ([CR 701.23e](https://yawgatog.com/resources/magic-rules/#R70123e)), and shuffles. `x` is
/// the value of X the filter reads, as "a creature card with mana value X or less" does: the
/// resolving spell's.
#[inline]
pub fn search_library<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &mut Resolution<'_, L>,
    player: Seat,
    owner: Seat,
    filter: Filter,
    n: u32,
    x: u32,
) -> Result<Bitboard<L::Slot>, Stop> {
    library_picks(
        game,
        resolution,
        (player, owner),
        filter,
        n,
        Some(x),
        Purpose::Search,
    )
}

fn library_picks<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &mut Resolution<'_, L>,
    (player, owner): (Seat, Seat),
    filter: Filter,
    n: u32,
    x: Option<u32>,
    purpose: Purpose,
) -> Result<Bitboard<L::Slot>, Stop> {
    let min = if filter == Filter::Any { n } else { 0 };
    let prompt = Prompt::new(purpose).most(u16::try_from(n).unwrap_or(u16::MAX));
    // The prompt names what the search finds, as the card says it.
    let found = resolution.described_by(filter, |resolution| {
        if purpose != Purpose::Search
            || (game.table.can(Capability::CastWhileSearching) && player == owner && n != 0)
        {
            return search_one_at_a_time(game, resolution, player, filter, min, n, prompt, x);
        }
        let library = game.state.zone(ZoneKey::Of(owner, Zone::Library));
        zones::look_at(game, player, library);
        let words = resolution.words(game);
        let found = x.map_or(Bitboard::EMPTY, |x| {
            filter.select_x(game.state, game.table, library, player, &words, x)
        });
        let limit = n.min(found.count());
        choices::pick_up_to(
            game,
            resolution,
            player,
            found,
            min.min(limit),
            limit,
            prompt,
        )
    })?;
    searched(game, player, owner)?;
    Ok(found)
}

/// `player` searched `owner`'s library: if it is their own, the abilities that trigger on a
/// player searching their library trigger ([CR 701.23f]): "Any abilities that trigger on a
/// library being searched will trigger." A search that found nothing is one all the same. A
/// search of another player's library is no search of one's own, as Archivist of Oghma's
/// ruling says: "If an opponent searches your library or another opponent's library,
/// Archivist of Oghma's ability won't trigger." The shared library of the shared-deck format
/// is every player's own. One test in a game whose cards listen for no act.
///
/// [CR 701.23f]: https://yawgatog.com/resources/magic-rules/#R70123f
#[inline]
fn searched<L: Layout>(game: &mut Game<'_, L>, player: Seat, owner: Seat) -> Result<(), Full> {
    if player == owner && game.table.listens_anywhere().hears(EventKind::Acted) {
        crate::stack::trigger::player_acted(game.state, game.table, player, Act::SearchOwnLibrary)?;
    }
    Ok(())
}

/// Recompute the eligible cards after each pick when the search restricts the
/// whole set. A card in the player's own library can also permit a cast before
/// any card has been found.
/// See [CR 608.2g]: "That spell becomes the topmost object on the stack, and the currently
/// resolving spell or ability continues to resolve". The cast or its payment can change
/// the library, so each question uses the cards that are still there.
///
/// [CR 608.2g]: https://yawgatog.com/resources/magic-rules/#R6082g
#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "reads each face the player may cast while searching"
)]
#[allow(clippy::too_many_arguments, clippy::too_many_lines)]
fn search_one_at_a_time<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &mut Resolution<'_, L>,
    player: Seat,
    filter: Filter,
    min: u32,
    n: u32,
    prompt: Prompt,
    x: Option<u32>,
) -> Result<Bitboard<L::Slot>, Stop> {
    loop {
        let library = game.state.zone(ZoneKey::Of(player, Zone::Library));
        zones::look_at(game, player, library);
        let words = resolution.words(game);
        let found = x.map_or(Bitboard::EMPTY, |x| {
            filter.select_x(game.state, game.table, library, player, &words, x)
        });
        let must_find = min > 0 && !found.is_empty();
        let pick = if game.table.can(Capability::CastWhileSearching) {
            choices::search_pick(game, resolution, player, found, library, must_find, prompt)?
        } else {
            if found.is_empty() {
                return Ok(Bitboard::EMPTY);
            }
            let Some(slot) = choices::pick_or_end(game, resolution, player, found, prompt)? else {
                return Ok(Bitboard::EMPTY);
            };
            Opt::Object(slot)
        };
        if let Opt::Cast { slot, face, .. } = pick {
            if cfg!(debug_assertions) {
                let def = game
                    .state
                    .card_def(game.table, slot)
                    .expect("a card offered to cast");
                for ability in def.face(face).abilities {
                    if ability.permits_cast_while_searching() {
                        crate::coverage::hit(ability);
                    }
                }
            }
            cast_during_resolution(game, resolution, player, pick, CastTerms::PLAIN)?;
            continue;
        }
        let Opt::Object(slot) = pick else {
            debug_assert_eq!(pick, Opt::Done);
            return Ok(Bitboard::EMPTY);
        };
        let first = Bitboard::single(slot);
        // CR 701.23a: "find a card that matches the given description." A card that matches
        // two of them fills either place, so the next may be any card that leaves every card
        // picked a place of its own.
        if prompt.purpose == Purpose::SearchPair
            && let Filter::AnyOf(kinds) = filter
        {
            let groups: Vec<Bitboard<L::Slot>> = kinds
                .iter()
                .map(|kind| {
                    kind.select_x(
                        game.state,
                        game.table,
                        found,
                        player,
                        &words,
                        x.unwrap_or(0),
                    )
                })
                .collect();
            let mut chosen = first;
            while (chosen.count() as usize) < groups.len() {
                let left = (found & !chosen)
                    .filter(|candidate| each_fills_a_place(&groups, chosen, candidate));
                if left.is_empty() {
                    break;
                }
                let remaining = u16::try_from(groups.len()).unwrap_or(u16::MAX)
                    - u16::try_from(chosen.count()).unwrap_or(u16::MAX);
                let Some(next) =
                    choices::pick_or_end(game, resolution, player, left, prompt.most(remaining))?
                else {
                    break;
                };
                chosen.insert(next);
            }
            return Ok(chosen);
        }
        if prompt.purpose == Purpose::SearchDifferentNames {
            let mut chosen = first;
            while chosen.count() < n {
                // See CR 201.2a: "Two or more objects have the same name if they have
                // at least one name in common". Compare both halves of split cards.
                let left = (found & !chosen).filter(|candidate| {
                    let names = game.state.copiable(candidate).names(game.table);
                    !chosen.any(|old| {
                        names
                            .into_iter()
                            .flatten()
                            .any(|name| game.state.has_name(game.table, old, name))
                    })
                });
                if left.is_empty() {
                    break;
                }
                let remaining = u16::try_from(n - chosen.count()).unwrap_or(u16::MAX);
                let Some(next) =
                    choices::pick_or_end(game, resolution, player, left, prompt.most(remaining))?
                else {
                    break;
                };
                chosen.insert(next);
            }
            return Ok(chosen);
        }
        let rest = choices::pick_up_to(
            game,
            resolution,
            player,
            found & !first,
            // Minimum remaining cards to find floors at 0 once satisfied.
            min.saturating_sub(1),
            n - 1,
            prompt,
        )?;
        return Ok(first | rest);
    }
}

/// Whether each card of `chosen` and `more` can fill a place of its own: a different one of
/// `groups`, each the cards that pass one of the search's descriptions.
fn each_fills_a_place<S: SlotId>(groups: &[Bitboard<S>], chosen: Bitboard<S>, more: S) -> bool {
    fn place<S: SlotId>(groups: &[Bitboard<S>], cards: &[S], taken: u32) -> bool {
        let Some((&card, rest)) = cards.split_first() else {
            return true;
        };
        groups.iter().enumerate().any(|(i, group)| {
            taken & (1 << i) == 0 && group.contains(card) && place(groups, rest, taken | (1 << i))
        })
    }
    let mut cards = vec![more];
    let mut rest = chosen;
    while let Some(card) = rest.min(|slot| slot) {
        rest.remove(card);
        cards.push(card);
    }
    place(groups, &cards, 0)
}

/// The value that a stat in the filter of a search is compared with, settled once, before anyone
/// searches: the amount it names, as "mana value equal to 1 plus the sacrificed artifact's
/// mana value" ([`Filter::reads_amount`]), or else the X of the spell or ability. No card has
/// a mana value equal to a negative number or below it, so there is none and the search finds
/// nothing (see [CR 107.1b]): "If a calculation or comparison needs to use a negative value,
/// it does so."
///
/// [CR 107.1b]: https://yawgatog.com/resources/magic-rules/#R1071b
fn compared_with<L: Layout>(run: &Run<'_, '_, L>, filter: Filter) -> Result<Option<u32>, Full> {
    let Some(amount) = filter.reads_amount() else {
        return run.scene().count_amount(Amount::X).map(Some);
    };
    let value = run.scene().value(*amount)?;
    Ok((value >= 0).then(|| u32::try_from(value).unwrap_or(u32::MAX)))
}

/// [`Effect::Search`](vellum_card::Effect::Search): "[Player] searches their library for
/// [count] [filter] cards" (CR 701.23a). [`Found`] says where they go and when the
/// library is shuffled. The cards found are revealed where the effect says so
/// ([CR 701.23e](https://yawgatog.com/resources/magic-rules/#R70123e)): "If the effect that
/// contains the search instruction doesn't also contain instructions to reveal the found
/// card(s), then they're not revealed." A player who finds nothing shuffles all the same
/// ([`shuffle::shuffle`]); one told to search for no cards does neither. The outcome is the
/// cards found.
pub(crate) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
    filter: Filter,
    count: Amount,
    found: Found,
) -> Result<Outcome<L>, Stop> {
    let count = run.scene().count_amount(count)?;
    if count == 0 {
        return Ok(Outcome::NOTHING);
    }
    let x = compared_with(run, filter)?;
    let mut all = Bitboard::EMPTY;
    for player in run.in_turn_order(players) {
        let (game, resolution) = run.resolving();
        let restriction = match found {
            Found::RevealOneOfEachToHand | Found::OneOfEach(_) => Purpose::SearchPair,
            Found::DifferentNamesOpponentSplit { .. }
            | Found::DifferentNamesOntoBattlefieldTapped => Purpose::SearchDifferentNames,
            Found::OntoBattlefieldTappedWithoutShuffle
            | Found::ToHand
            | Found::ItToHand
            | Found::RevealToHand
            | Found::OntoBattlefield
            | Found::ThatCardOntoBattlefield
            | Found::OntoBattlefieldTapped
            | Found::IntoGraveyard
            | Found::OnTopAfterShuffle
            | Found::RevealOnTopAfterShuffle
            | Found::Exile
            | Found::Split { .. }
            | Found::Sorted { .. }
            | Found::ExileFaceDown
            | Found::TappedWithCounters { .. } => Purpose::Search,
        };
        let cards = library_picks(
            game,
            resolution,
            (player, player),
            filter,
            count,
            x,
            restriction,
        )?;
        match found {
            Found::ToHand | Found::ItToHand => {
                for &slot in game.state.in_game_order(game.table, cards)?.iter() {
                    let card = game.state.object_ref(slot);
                    zones::move_to_by(game, player, card, Zone::Hand, Reason::Effect)?;
                }
            }
            Found::DifferentNamesOpponentSplit { to_graveyard } => {
                opponent_split(run, player, cards, to_graveyard)?;
            }
            Found::RevealToHand | Found::RevealOneOfEachToHand => {
                let order = game.state.in_game_order(game.table, cards)?;
                for &slot in order.iter() {
                    reveal::reveal(game, player, slot);
                }
                for &slot in order.iter() {
                    let card = game.state.object_ref(slot);
                    zones::move_to_by(game, player, card, Zone::Hand, Reason::Effect)?;
                }
            }
            Found::OntoBattlefield | Found::ThatCardOntoBattlefield => {
                zones::put_onto_battlefield_by(game, player, cards)?;
            }
            Found::OntoBattlefieldTappedWithoutShuffle => {
                zones::put_onto_battlefield_tapped(game, player, cards)?;
                all |= cards;
                continue;
            }
            Found::OntoBattlefieldTapped | Found::DifferentNamesOntoBattlefieldTapped => {
                zones::put_onto_battlefield_tapped(game, player, cards)?;
            }
            Found::Split { first, rest } => split(game, resolution, player, cards, first, rest)?,
            Found::TappedWithCounters { kind, count } => {
                zones::put_onto_battlefield_counted(game, player, cards, kind, count)?;
            }
            Found::OneOfEach(to) => library::put_to(game, player, cards, to)?,
            Found::Sorted {
                mana_value_at_most,
                then,
                otherwise,
            } => {
                let places = (then, otherwise);
                sorted(game, resolution, player, cards, mana_value_at_most, places)?;
            }
            Found::IntoGraveyard => {
                zones::move_all_by(game, player, cards, Zone::Graveyard, Reason::Effect)?;
            }
            Found::Exile => {
                zones::move_all_by(game, player, cards, Zone::Exile, Reason::Effect)?;
            }
            Found::ExileFaceDown => {
                zones::exile_face_down_by(game, player, cards, Reason::Effect)?;
            }
            Found::OnTopAfterShuffle | Found::RevealOnTopAfterShuffle => {
                let show = (found == Found::RevealOnTopAfterShuffle).then_some(player);
                all |= shuffle_then_put_on_top(game, resolution, player, cards, show)?;
                continue;
            }
        }
        shuffle::shuffle(run.game(), player)?;
        all |= cards;
    }
    Ok(Outcome::acted_on(run.state(), all))
}

/// [`Effect::ChooseCards`](vellum_card::Effect::ChooseCards): "[Player] searches [zones] for
/// [count] cards", as Doomsday searches "your library and graveyard for five cards". The
/// player looks at the cards of a hidden zone among them
/// ([CR 701.23a](https://yawgatog.com/resources/magic-rules/#R70123a)): "look at all cards in
/// that zone (even if it's a hidden zone)". With no quality stated, they must find as many as
/// there are up to `count` (see CR 701.23b), so the pick offers no end, and with no more than
/// that, all of them are found unasked. Nothing is revealed
/// ([CR 701.23e](https://yawgatog.com/resources/magic-rules/#R70123e)): "If the effect that
/// contains the search instruction doesn't also contain instructions to reveal the found
/// card(s), then they're not revealed." Nothing is shuffled: the instructions after say what
/// happens to the cards found, which are the outcome.
#[cold]
#[inline(never)]
pub(crate) fn cards_instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
    among: Objects,
    count: Amount,
    (up_to, prompt): (bool, Prompt),
) -> Result<Outcome<L>, Stop> {
    let count = run.scene().count_amount(count)?;
    let candidates = run.scene().objects(among);
    let Some(player) = run.one(players) else {
        return Ok(Outcome::NOTHING);
    };
    if count == 0 {
        return Ok(Outcome::NOTHING);
    }
    // Doomsday's "Search your library and graveyard": a search of the player's own library,
    // whatever it finds. The player looks at the hidden cards even when there are no more than
    // `count` and all are found unasked (CR 701.23a), so the player who then puts them in any
    // order knows them, in the game and in every world a search deals from it.
    if let Objects::CardsIn { players, zones } = among
        && zones.contains(&Zone::Library)
        && let Some(owner) = run.one(*players)
    {
        let (game, _) = run.resolving();
        searched(game, player, owner)?;
        let s = &*game.state;
        let hidden = candidates.filter(|slot| !s.object(slot).zone().is_public());
        zones::look_at(game, player, hidden);
    }
    if candidates.is_empty() {
        return Ok(Outcome::NOTHING);
    }
    if up_to {
        return any_number(run, player, candidates, count, prompt);
    }
    if count >= candidates.count() {
        return Ok(Outcome::acted_on(run.state(), candidates));
    }
    let (game, resolution) = run.resolving();
    let s = &*game.state;
    let hidden = candidates.filter(|slot| !s.object(slot).zone().is_public());
    zones::look_at(game, player, hidden);
    let prompt = prompt.most(u16::try_from(count).unwrap_or(u16::MAX));
    let found = choices::pick_up_to(game, resolution, player, candidates, count, count, prompt)?;
    Ok(Outcome::acted_on(run.state(), found))
}

/// "Any number of [candidates]", up to `count`, none included (see [CR 107.1c]): `player` picks
/// them one at a time, and may end at each pick. The run keeps the order they were chosen in, for
/// an instruction that acts on one after another ([`Run::picked`]).
///
/// [CR 107.1c]: https://yawgatog.com/resources/magic-rules/#R1071c
fn any_number<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Seat,
    candidates: Bitboard<L::Slot>,
    count: u32,
    prompt: Prompt,
) -> Result<Outcome<L>, Stop> {
    let (game, resolution) = run.resolving();
    let most = count.min(candidates.count());
    let shown = u16::try_from(most).unwrap_or(u16::MAX);
    let prompt = prompt.most(shown);
    let mut picked = Vec::new();
    let mut left = candidates;
    while (picked.len() as u64) < u64::from(most) {
        let Some(slot) = choices::pick_or_end(game, resolution, player, left, prompt)? else {
            break;
        };
        left.remove(slot);
        picked.push(slot);
    }
    let chosen = picked.iter().copied().collect();
    run.picked(picked);
    Ok(Outcome::acted_on(run.state(), chosen))
}

/// [`Effect::SearchZones`](vellum_card::Effect::SearchZones): "[Searcher] searches [owner]'s
/// [zones] for [count] [filter] cards", as Surgical Extraction searches "its owner's
/// graveyard, hand, and library". One pick covers every zone. The searcher looks at every card
/// of a hidden zone among them
/// ([CR 701.23a](https://yawgatog.com/resources/magic-rules/#R70123a)): "look at all cards in
/// that zone (even if it's a hidden zone)", and no other player sees them. With a quality
/// stated, they may find fewer or none
/// ([CR 701.23b](https://yawgatog.com/resources/magic-rules/#R70123b)): "that player isn't
/// required to find some or all of those cards even if they're present in that zone." Nothing
/// is revealed (CR 701.23e). A library searched is shuffled by its owner, whether or not
/// anything was found in it. The outcome is the cards found.
///
/// Out of line: a game without a card that searches so never comes here.
#[cold]
#[inline(never)]
#[allow(clippy::too_many_arguments)]
pub(crate) fn zones_instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    searcher: Players,
    owner: Players,
    zones: &[Zone],
    filter: Filter,
    count: Amount,
    found: Found,
    either: bool,
) -> Result<Outcome<L>, Stop> {
    let count = run.scene().count_amount(count)?;
    let (Some(searcher), Some(owner)) = (run.one(searcher), run.one(owner)) else {
        return Ok(Outcome::NOTHING);
    };
    if count == 0 {
        return Ok(Outcome::NOTHING);
    }
    let zones = if either {
        zones_to_search(run, searcher, zones)?
    } else {
        zones
    };
    let mut looked_through = Bitboard::EMPTY;
    for &zone in zones {
        looked_through |= run.state().zone(ZoneKey::Of(owner, zone));
    }
    let candidates = run.scene().passing(looked_through, filter);
    let (game, resolution) = run.resolving();
    let s = &*game.state;
    let hidden = looked_through.filter(|slot| !s.object(slot).zone().is_public());
    zones::look_at(game, searcher, hidden);
    let limit = count.min(candidates.count());
    let min = if filter == Filter::Any { limit } else { 0 };
    // The prompt says where the cards found go where that is exile, which a UI words as its
    // own browser (Arena's "Exile").
    let place = match found {
        Found::Exile | Found::ExileFaceDown => prompt::Place::Exile,
        Found::DifferentNamesOpponentSplit { .. }
        | Found::DifferentNamesOntoBattlefieldTapped
        | Found::RevealOneOfEachToHand
        | Found::OneOfEach(_)
        | Found::Sorted { .. }
        | Found::TappedWithCounters { .. }
        | Found::OntoBattlefieldTappedWithoutShuffle => unreachable!("library search only"),
        Found::ToHand
        | Found::ItToHand
        | Found::RevealToHand
        | Found::OntoBattlefield
        | Found::ThatCardOntoBattlefield
        | Found::OntoBattlefieldTapped
        | Found::Split { .. }
        | Found::IntoGraveyard
        | Found::OnTopAfterShuffle
        | Found::RevealOnTopAfterShuffle => prompt::Place::None,
    };
    let prompt = Prompt::new(Purpose::Search)
        .most(u16::try_from(count).unwrap_or(u16::MAX))
        .places(place, prompt::Place::None);
    let cards = resolution.described_by(filter, |resolution| {
        choices::pick_up_to(game, resolution, searcher, candidates, min, limit, prompt)
    })?;
    if zones.contains(&Zone::Library) {
        searched(game, searcher, owner)?;
    }
    match found {
        Found::DifferentNamesOpponentSplit { .. }
        | Found::DifferentNamesOntoBattlefieldTapped
        | Found::RevealOneOfEachToHand
        | Found::OneOfEach(_)
        | Found::Sorted { .. }
        | Found::TappedWithCounters { .. }
        | Found::OntoBattlefieldTappedWithoutShuffle => unreachable!("library search only"),
        Found::Exile => zones::move_all_by(game, searcher, cards, Zone::Exile, Reason::Effect)?,
        Found::ExileFaceDown => {
            zones::exile_face_down_by(game, searcher, cards, Reason::Effect)?;
        }
        Found::IntoGraveyard => {
            zones::move_all_by(game, searcher, cards, Zone::Graveyard, Reason::Effect)?;
        }
        Found::ToHand | Found::ItToHand | Found::RevealToHand => {
            for &slot in game.state.in_game_order(game.table, cards)?.iter() {
                if found == Found::RevealToHand {
                    reveal::reveal(game, searcher, slot);
                }
                let card = game.state.object_ref(slot);
                zones::move_to_by(game, searcher, card, Zone::Hand, Reason::Effect)?;
            }
        }
        Found::OntoBattlefield | Found::ThatCardOntoBattlefield => {
            zones::put_onto_battlefield_by(game, searcher, cards)?;
        }
        Found::OntoBattlefieldTapped => zones::put_onto_battlefield_tapped(game, searcher, cards)?,
        Found::Split { first, rest } => split(game, resolution, searcher, cards, first, rest)?,
        Found::OnTopAfterShuffle | Found::RevealOnTopAfterShuffle => {
            let show = (found == Found::RevealOnTopAfterShuffle).then_some(searcher);
            let placed = shuffle_then_put_on_top(game, resolution, owner, cards, show)?;
            return Ok(Outcome::acted_on(game.state, placed));
        }
    }
    if zones.contains(&Zone::Library) {
        shuffle::shuffle(game, owner)?;
    }
    Ok(Outcome::acted_on(game.state, cards))
}

/// "Search your library and/or graveyard": the searcher says where before looking (see
/// [CR 608.2d](https://yawgatog.com/resources/magic-rules/#R6082d)): "the player announces
/// these while applying the effect." Every choice is offered, since the library is hidden.
/// Only a library searched is shuffled (see CR 701.23).
#[cold]
#[inline(never)]
fn zones_to_search<L: Layout>(
    run: &mut Run<'_, '_, L>,
    searcher: Seat,
    zones: &[Zone],
) -> Result<&'static [Zone], Stop> {
    debug_assert_eq!(zones, [Zone::Library, Zone::Graveyard]);
    let (game, resolution) = run.resolving();
    let prompt = Prompt::new(Purpose::SearchZone);
    let chosen = choices::number_among(
        game,
        resolution,
        searcher,
        [
            Purpose::SEARCH_LIBRARY,
            Purpose::SEARCH_GRAVEYARD,
            Purpose::SEARCH_BOTH,
        ],
        prompt,
    )?;
    Ok(match chosen {
        Purpose::SEARCH_LIBRARY => &[Zone::Library],
        Purpose::SEARCH_GRAVEYARD => &[Zone::Graveyard],
        _ => &[Zone::Library, Zone::Graveyard],
    })
}

/// The revealed cards remain in the library until the opponent finishes choosing
/// (see CR 608.2c): "The controller of the spell or ability follows its instructions
/// in the order written." With too few cards, do as much as possible (see CR 609.3).
#[cold]
fn opponent_split<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Seat,
    cards: Bitboard<L::Slot>,
    count: u8,
) -> Result<(), Stop> {
    for &slot in run.in_game_order(cards)?.iter() {
        reveal::reveal(run.game(), player, slot);
    }
    let chosen = if cards.count() <= u32::from(count) {
        cards
    } else if let Some(chooser) = choices::choose_opponent(run, player, Players::EachOpponent)? {
        let (game, resolution) = run.resolving();
        let prompt = Prompt::new(Purpose::Choose)
            .most(u16::from(count))
            .places(prompt::Place::Graveyard, prompt::Place::Battlefield);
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
    zones::put_onto_battlefield_tapped(run.game(), player, cards & !chosen)?;
    Ok(())
}

/// [`Found::Sorted`]: each card found is revealed (see
/// [CR 701.20a](https://yawgatog.com/resources/magic-rules/#R70120a)). Those whose mana value
/// in the library is at most `most` then go to the first place together, and the others to
/// the second (see [CR 101.4](https://yawgatog.com/resources/magic-rules/#R1014)).
#[cold]
#[inline(never)]
fn sorted<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &mut Resolution<'_, L>,
    player: Seat,
    cards: Bitboard<L::Slot>,
    most: i8,
    (then, otherwise): (PutTo, PutTo),
) -> Result<(), Stop> {
    let matching = vellum_card::prelude::mana_value_at_most(most);
    let words = resolution.words(game);
    let you = resolution.entry.controller();
    let mut fits = Bitboard::EMPTY;
    for &slot in game.state.in_game_order(game.table, cards)?.iter() {
        reveal::reveal(game, player, slot);
        if matching.matches_x(game.state, game.table, slot, you, &words, 0) {
            fits |= Bitboard::single(slot);
        }
    }
    library::put_to(game, player, fits, then)?;
    library::put_to(game, player, cards & !fits, otherwise)?;
    Ok(())
}

/// [`Found::Split`]: "put one [first] and the other [rest]", as Cultivate's "put one onto the
/// battlefield tapped and the other into your hand". With two or more cards found, `player`
/// chooses the one that goes to `first` as the instruction is followed
/// (see [CR 608.2d](https://yawgatog.com/resources/magic-rules/#R6082d)): "the player
/// announces these while applying the effect." That card goes first, then the others. One card found
/// goes to `first`, as Cultivate's ruling says of a search that finds one land.
#[cold]
#[inline(never)]
fn split<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &mut Resolution<'_, L>,
    player: Seat,
    cards: Bitboard<L::Slot>,
    first: PutTo,
    rest: PutTo,
) -> Result<(), Stop> {
    let one = if cards.count() > 1 {
        let prompt = Prompt::new(Purpose::Choose)
            .most(1)
            .places(library::place_of(first), library::place_of(rest));
        Bitboard::single(choices::pick(game, resolution, player, cards, prompt)?)
    } else {
        cards
    };
    library::put_to(game, player, one, first)?;
    library::put_to(game, player, cards & !one, rest)?;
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
fn shuffle_then_put_on_top<L: Layout>(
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
    if cards.count() > 1 {
        let prompt = Prompt::new(Purpose::Arrange).places(prompt::Place::Top, prompt::Place::Top);
        let mut unordered = cards;
        zones::library::order_on_top(game, resolution, player, &mut unordered, prompt, None)?;
    }
    let placed = game.state.shuffle_library_under(player, cards)?;
    game.sink.note(Event::LibraryShuffled { player });
    // Everyone can identify a single revealed card on top. For multiple cards,
    // only the ordering player knows which card is at each position (see CR 401.4).
    if reveal_by.is_some() && placed.sole().is_some() {
        for viewer in game.state.players().without(player).in_seat_order() {
            game.state.look(game.sink, viewer, placed);
        }
    }
    // Emit from the bottom up, so each card lands above the ones already placed.
    let library = game.state.library(player);
    let start = library.len() - usize::try_from(placed.count()).expect("library count fits usize");
    for &slot in &library[start..] {
        game.sink
            .note(Event::LibraryCardPlacedOnTop { player, slot });
    }
    Ok(placed)
}
