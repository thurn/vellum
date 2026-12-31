//! Search ([CR 701.23](https://yawgatog.com/resources/magic-rules/#R70123)).
//!
//! Implements: CR 701.23

mod described;

use vellum_card::SpecIx;
use vellum_card::{Act, Amount, CastTerms, Found, Objects, Players, Stat, prompt};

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
use crate::replacement::event::{EventKind, Reason};
use crate::resolution::Resolution;
use crate::state::{Count, Zone, ZoneKey};
use crate::table::Capability;
use crate::zones;
use crate::zones::library;
use described::Described;

mod control;
mod distinct;
mod found;
mod outside_split;
mod placed;
mod shared_out;
mod two;
mod zones_searched;

pub(crate) use distinct::each_fills_a_place;
pub(super) use distinct::with_different_names;
use found::{exile_face_down_with_source, exile_with_source, purpose};
pub(crate) use outside_split::outside_split;
pub(crate) use placed::shuffle_then_put_on_top;
use placed::{by_type, enters_instead_of_hand, split};
pub(super) use shared_out::opponent_shuffles_in;
use shared_out::{exiled_opponent_shuffles, opponent_shuffles, sorted};
pub(crate) use zones_searched::zones_instruction;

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
        &Described::by_x(x),
        Purpose::Search,
        None,
    )
    .map(|(cards, _)| cards)
}

#[allow(clippy::too_many_arguments)]
fn library_picks<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &mut Resolution<'_, L>,
    (player, owner): (Seat, Seat),
    filter: Filter,
    n: u32,
    described: &Described<L>,
    purpose: Purpose,
    pile: Option<Bitboard<L::Slot>>,
) -> Result<(Bitboard<L::Slot>, bool), Stop> {
    // See CR 101.2: an effect may stop the player from searching. The search is skipped without
    // triggering "searches their library" abilities; subsequent non-search instructions (such as
    // shuffling) still resolve.
    let you = resolution.controller();
    if crate::continuous::rule_change::cant_search(game, player, owner, you)? {
        return Ok((Bitboard::EMPTY, false));
    }
    let controlled = control::SearchControl::begin(game, player, owner)?;
    // CR 701.23f: "If searching a zone is replaced with searching a portion of that zone, any
    // other instructions that refer to searching the zone still apply."
    let portion = crate::replacement::library_searched(game, player, owner)?;
    let portion = match pile {
        Some(pile) => Some(within(pile, portion)),
        None => portion,
    };
    // Different names are a quality, so fewer may be found (see CR 701.23b).
    let any_cards = filter == Filter::Any && purpose != Purpose::SearchDifferentNames;
    let min = if any_cards { n } else { 0 };
    let prompt = Prompt::new(purpose).most(u16::try_from(n).unwrap_or(u16::MAX));
    // The prompt names what the search finds, as the card says it.
    let found = match resolution.described_by(filter, |resolution| {
        if purpose != Purpose::Search
            || described.total.is_some()
            || (game.table.can(Capability::CastWhileSearching) && player == owner && n != 0)
        {
            return search_one_at_a_time(
                game, resolution, player, filter, min, n, prompt, described, portion,
            );
        }
        let library = within(game.state.zone(ZoneKey::Of(owner, Zone::Library)), portion);
        zones::look_at(game, player, library);
        let words = resolution.words(game);
        let found = described.among(game, filter, library, player, &words);
        let limit = n.min(game.state.unstacked(found).count());
        choices::pick_up_to(
            game,
            resolution,
            player,
            found,
            min.min(limit),
            limit,
            prompt,
        )
    }) {
        Ok(found) => found,
        Err(err) => {
            if !matches!(err, Stop::Pause)
                && let Some(control) = controlled
            {
                control.abort(game);
            }
            return Err(err);
        }
    };
    let exiled = match controlled {
        Some(control) => control.finish_and_exile(game, resolution, player, found)?,
        None => false,
    };
    searched(game, player, owner)?;
    Ok((found, exiled))
}

/// The cards of `library` that a search looks at: those of `portion`, if it searches only that
/// ([`crate::replacement::library_searched`]).
#[inline]
fn within<S: SlotId>(library: Bitboard<S>, portion: Option<Bitboard<S>>) -> Bitboard<S> {
    portion.map_or(library, |portion| library & portion)
}

/// `player` searched `owner`'s library: if it is their own, the abilities that trigger on a
/// player searching their library trigger ([CR 701.23f]): "Any abilities that trigger on a
/// library being searched will trigger." A search that found nothing is one all the same. A
/// search of another player's library is no search of one's own, as Archivist of Oghma's
/// ruling says: "If an opponent searches your library or another opponent's library,
/// Archivist of Oghma's ability won't trigger." The shared library of the shared-deck format
/// is every player's own. The search is counted for the turn where a card asks whether there was
/// one ([`vellum_card::Tally::SearchedLibrary`]). One load of the table and one test in a game
/// whose cards do neither.
///
/// [CR 701.23f]: https://yawgatog.com/resources/magic-rules/#R70123f
#[inline]
pub(super) fn searched<L: Layout>(
    game: &mut Game<'_, L>,
    player: Seat,
    owner: Seat,
) -> Result<(), Full> {
    if player != owner {
        return Ok(());
    }
    (game.state).count(game.table, Count::LibrarySearches, player)?;
    if game.table.listens_anywhere().hears(EventKind::Acted) {
        crate::stack::trigger::player_acted(game.state, game.table, player, Act::SearchOwnLibrary)?;
    }
    Ok(())
}

/// "Search the other pile for a card": `player` searches `pile`, cards of their own library, for
/// one card, which they must find where the pile holds any (see CR 701.23d). Returns the card
/// found, still in the library; nothing where it was exiled as it was found.
pub(crate) fn search_pile<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &mut Resolution<'_, L>,
    player: Seat,
    pile: Bitboard<L::Slot>,
) -> Result<Bitboard<L::Slot>, Stop> {
    let (found, exiled) = library_picks(
        game,
        resolution,
        (player, player),
        Filter::Any,
        1,
        &Described::by_x(0),
        Purpose::Search,
        Some(pile),
    )?;
    Ok(if exiled { Bitboard::EMPTY } else { found })
}

/// Recompute the eligible cards after each pick when the search restricts the
/// whole set. A card in the player's own library can also permit a cast before
/// any card has been found.
/// See [CR 608.2g]: "That spell becomes the topmost object on the stack, and the currently
/// resolving spell or ability continues to resolve". The cast or its payment can change
/// the library, so each question uses the cards that are still there, of the `portion` searched
/// if it is not the whole library.
///
/// [CR 608.2g]: https://yawgatog.com/resources/magic-rules/#R6082g
#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "reads each face the player may cast while searching"
)]
#[allow(clippy::too_many_arguments)]
fn search_one_at_a_time<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &mut Resolution<'_, L>,
    player: Seat,
    filter: Filter,
    min: u32,
    n: u32,
    prompt: Prompt,
    described: &Described<L>,
    portion: Option<Bitboard<L::Slot>>,
) -> Result<Bitboard<L::Slot>, Stop> {
    loop {
        let library = within(game.state.zone(ZoneKey::Of(player, Zone::Library)), portion);
        zones::look_at(game, player, library);
        let words = resolution.words(game);
        let mut found = described.among(game, filter, library, player, &words);
        if described.two {
            found = two::pairable(game, found);
        }
        if let Some((stat, total)) = described.total {
            found = fitting(game, found, stat, total.into());
        }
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
        if let Opt::Cast { slot, how } = pick {
            let face = how.face();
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
        if let Some((stat, total)) = described.total {
            return more_that_fit(game, resolution, player, found, slot, (stat, total), prompt);
        }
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
                        described.x.unwrap_or(0),
                    )
                })
                .collect();
            let mut chosen = first;
            while (game.state.unstacked(chosen).count() as usize) < groups.len() {
                let left = (found & !chosen)
                    .filter(|candidate| each_fills_a_place(&groups, chosen, candidate));
                if left.is_empty() {
                    break;
                }
                let remaining = u16::try_from(groups.len()).unwrap_or(u16::MAX)
                    - u16::try_from(game.state.unstacked(chosen).count()).unwrap_or(u16::MAX);
                let Some(next) =
                    choices::pick_or_end(game, resolution, player, left, prompt.most(remaining))?
                else {
                    break;
                };
                chosen.insert(next);
            }
            return Ok(chosen);
        }
        if prompt.purpose == Purpose::SearchDifferentPowers {
            use crate::casting::targets::different;
            let mut chosen = first;
            while game.state.unstacked(chosen).count() < n {
                let left = (found & !chosen).filter(|candidate| {
                    !chosen.any(|old| {
                        !different::differ(
                            game.state,
                            game.table,
                            vellum_card::Quality::Power,
                            candidate,
                            old,
                        )
                    })
                });
                if left.is_empty() {
                    break;
                }
                let remaining =
                    u16::try_from(n - game.state.unstacked(chosen).count()).unwrap_or(u16::MAX);
                let Some(next) =
                    choices::pick_or_end(game, resolution, player, left, prompt.most(remaining))?
                else {
                    break;
                };
                chosen.insert(next);
            }
            return Ok(chosen);
        }
        if described.sharing_land_type {
            return found::with_shared_land_type(game, resolution, player, found, first, n, prompt);
        }
        if described.two {
            return two::second(game, resolution, player, found, slot, prompt);
        }
        if prompt.purpose == Purpose::SearchDifferentNames {
            return with_different_names(game, resolution, player, found, first, n, prompt);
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

/// The value that a stat in the filter of a search is compared with, settled once, before anyone
/// searches: the amount it names, as "mana value equal to 1 plus the sacrificed artifact's
/// mana value" ([`Filter::reads_amount`]), the source's power, as it last was if it has left (see
/// CR 608.2h: [`Filter::reads_source_power`]), or else the X of the spell or ability. For a filter that
/// asks for a color shared with the source ([`Filter::reads_this_colors`]), it is the source's
/// colors, as they last were if it has left (see CR 608.2h). No card has
/// a mana value equal to a negative number or below it, so there is none and the search finds
/// nothing (see [CR 107.1b]): "If a calculation or comparison needs to use a negative value,
/// it does so."
///
/// [CR 107.1b]: https://yawgatog.com/resources/magic-rules/#R1071b
fn compared_with<L: Layout>(run: &Run<'_, '_, L>, filter: Filter) -> Result<Option<u32>, Full> {
    if filter.reads_this_colors() {
        let scene = run.scene();
        let source = run.resolution().source();
        let colors = source.map_or(0, |source| {
            crate::mana::colors_of_source(scene.s, scene.t, source)
        });
        return Ok(Some(colors.into()));
    }
    let amount = if filter.reads_source_power() {
        Amount::Power(Objects::This)
    } else if let Some(amount) = filter.reads_amount() {
        *amount
    } else {
        return run.scene().count_amount(Amount::X).map(Some);
    };
    let value = run.scene().value(amount)?;
    Ok((value >= 0).then(|| u32::try_from(value).unwrap_or(u32::MAX)))
}

/// The cards of `found` whose `stat` is at most `room`.
fn fitting<L: Layout>(
    game: &Game<'_, L>,
    found: Bitboard<L::Slot>,
    stat: Stat,
    room: i64,
) -> Bitboard<L::Slot> {
    found.filter(|slot| game.state.filter_stat(game.table, slot, stat) <= room)
}

/// The rest of a search whose cards' `stat` adds up to at most `total`, after `first`: each pick
/// offers the cards of `found` that still fit, until the player ends it or none does.
#[cold]
#[inline(never)]
fn more_that_fit<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &mut Resolution<'_, L>,
    player: Seat,
    found: Bitboard<L::Slot>,
    first: L::Slot,
    (stat, total): (Stat, u8),
    prompt: Prompt,
) -> Result<Bitboard<L::Slot>, Stop> {
    let mut chosen = Bitboard::single(first);
    let mut room = i64::from(total) - game.state.filter_stat(game.table, first, stat);
    loop {
        let left = fitting(game, found & !chosen, stat, room);
        if left.is_empty() {
            return Ok(chosen);
        }
        let Some(next) = choices::pick_or_end(game, resolution, player, left, prompt)? else {
            return Ok(chosen);
        };
        room -= game.state.filter_stat(game.table, next, stat);
        chosen.insert(next);
    }
}

/// How many cards an instruction to search for `amount` of them tells `players` to find at most,
/// or `None` if it tells them to search for nothing at all, so that they neither search nor
/// shuffle.
///
/// A chosen or measured X limits what an instructed search can find. A count of prior events can
/// instead mean that no search was instructed for this player, as "for each land sacrificed this
/// way, its controller may search" does for one who sacrificed none. "Search your library for up to
/// X Forest cards, where X is the number of permanents destroyed this way" is your search, and your
/// shuffle, even when nothing was destroyed. So is one for "up to X", where X is how many players
/// have more of something than you, and one for up to the total that join forces raised.
pub(crate) fn instructed<L: Layout>(
    run: &Run<'_, '_, L>,
    players: Players,
    amount: Amount,
) -> Result<Option<u32>, Full> {
    let count = run.scene().count_amount(amount)?;
    let yours = players == Players::You
        && matches!(
            amount,
            Amount::DestroyedThisWay
                | Amount::PlayersWithMore(..)
                | Amount::PlayersWithAtLeastMore(..)
        );
    // Join forces' X is such a number, for every player who searches.
    let joined = run.has_joined_total() && matches!(amount, Amount::ThatMany);
    let searches = count != 0 || yours || joined || matches!(amount, Amount::X | Amount::Count(_));
    Ok(searches.then_some(count))
}

/// [`Effect::Search`](vellum_card::Effect::Search): "[Player] searches their library for
/// [count] [filter] cards" (CR 701.23a). [`Found`] says where they go and when the
/// library is shuffled. The cards found are revealed where the effect says so
/// ([CR 701.23e](https://yawgatog.com/resources/magic-rules/#R70123e)): "If the effect that
/// contains the search instruction doesn't also contain instructions to reveal the found
/// card(s), then they're not revealed." A player who finds nothing shuffles all the same
/// ([`shuffle::shuffle`]). An instruction to search for up to X and then shuffle applies
/// even when X is zero (see [CR 608.2c]): "The controller of the spell or ability follows
/// its instructions in the order written." The outcome is the cards found.
///
/// [CR 608.2c]: https://yawgatog.com/resources/magic-rules/#R6082c
pub(crate) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
    filter: Filter,
    amount: Amount,
    found: Found,
) -> Result<Outcome<L>, Stop> {
    let Some(count) = instructed(run, players, amount)? else {
        return Ok(Outcome::NOTHING);
    };
    let x = compared_with(run, filter)?;
    let mut all = Bitboard::EMPTY;
    for player in run.in_turn_order(players) {
        let mut described = Described::of(run, player, filter, x);
        described.two = found == Found::DifferentNamesOpponentSplitToHand;
        described.sharing_land_type = found == Found::TappedSharingLandType;
        if let Found::OntoBattlefieldUpToTotal { stat, total } = found {
            described.total = Some((stat, total));
        }
        if found == Found::KeepWithoutShuffle {
            described.kept = run.scene().objects(Objects::Those);
        } else if let Some(held) = run.held_finds() {
            described.kept = held;
        }
        let (game, resolution) = run.resolving();
        let (cards, exiled) = library_picks(
            game,
            resolution,
            (player, player),
            filter,
            count,
            &described,
            purpose(found),
            None,
        )?;
        if exiled {
            if !matches!(
                found,
                Found::OntoBattlefieldTappedWithoutShuffle
                    | Found::OntoBattlefieldWithoutShuffle
                    | Found::KeepWithoutShuffle
            ) {
                shuffle::shuffle(run.game(), player)?;
            }
            continue;
        }
        // The cards of every player enter together, and then the players shuffle
        // (`Run::search_together`).
        if run.hold_find(player, cards) {
            continue;
        }
        let (game, resolution) = run.resolving();
        match found {
            Found::ToHand | Found::ItToHand => {
                for &slot in game.state.in_game_order(game.table, cards)?.iter() {
                    let card = game.state.object_ref(slot);
                    zones::move_to_by(game, player, card, Zone::Hand, Reason::Effect)?;
                }
            }
            Found::DifferentNamesOpponentSplit { to_graveyard } => {
                two::opponent_split(run, player, cards, to_graveyard, prompt::Place::Battlefield)?;
            }
            Found::DifferentNamesOpponentSplitRestToHand { to_graveyard } => {
                two::opponent_split(run, player, cards, to_graveyard, prompt::Place::Hand)?;
            }
            Found::DifferentNamesTargetSplitRestToHand { to_graveyard } => {
                let chooser = Players::Target(SpecIx::new(0));
                two::split_by(
                    run,
                    player,
                    cards,
                    to_graveyard,
                    prompt::Place::Hand,
                    chooser,
                )?;
            }
            Found::DifferentNamesOpponentSplitToHand => {
                two::opponent_splits(run, player, cards)?;
            }
            Found::DifferentQualityOpponentShuffles { shuffle, .. } => {
                opponent_shuffles(run, player, cards, shuffle)?;
            }
            Found::DifferentNamesOpponentShuffle { to_library } => {
                opponent_shuffles_in(run, player, cards, to_library)?;
            }
            Found::DifferentNamesExileOpponentShuffles { to_library } => {
                all |= exiled_opponent_shuffles(run, player, cards, to_library)?;
                shuffle::shuffle(run.game(), player)?;
                continue;
            }
            Found::RevealToHand
            | Found::RevealOneOfEachToHand
            | Found::DifferentNamesRevealToHand => {
                let order = game.state.in_game_order(game.table, cards)?;
                for &slot in order.iter() {
                    reveal::reveal(game, player, slot);
                }
                for &slot in order.iter() {
                    let card = game.state.object_ref(slot);
                    zones::move_to_by(game, player, card, Zone::Hand, Reason::Effect)?;
                }
            }
            Found::RandomDistinctToHand { required } => {
                found::random_distinct_to_hand(game, player, cards, required)?;
            }
            Found::OntoBattlefield
            | Found::ThatCardOntoBattlefield
            | Found::DifferentNamesOntoBattlefield
            | Found::OntoBattlefieldUpToTotal { .. } => {
                zones::put_onto_battlefield_by(game, player, cards)?;
            }
            Found::OntoBattlefieldAttachedToThis => {
                zones::put_onto_battlefield_attached_to_source(game, resolution, player, cards)?;
            }
            Found::OntoBattlefieldAttachedToTarget => {
                found::attach_to_target(run, player, cards)?;
            }
            Found::OntoBattlefieldAttachedToPlayer(to) => {
                found::attach_to_player(run, player, cards, to)?;
            }
            Found::OntoBattlefieldTappedWithoutShuffle => {
                zones::put_onto_battlefield_tapped(game, player, cards)?;
                all |= cards;
                continue;
            }
            Found::OntoBattlefieldWithoutShuffle => {
                zones::put_onto_battlefield_by(game, player, cards)?;
                all |= cards;
                continue;
            }
            // Leave the found cards in the library so a following instruction can move them
            // together with other objects before shuffling (see CR 701.23b: "that player isn't
            // required to find some or all of those cards").
            Found::KeepWithoutShuffle => {
                all |= cards;
                continue;
            }
            Found::OntoBattlefieldTapped
            | Found::OntoBattlefieldTappedOneUnderYou
            | Found::TappedSharingLandType
            | Found::DifferentNamesOntoBattlefieldTapped => {
                zones::put_onto_battlefield_tapped(game, player, cards)?;
            }
            Found::Split { first, rest } => {
                split(game, resolution, player, cards, 1, (first, rest))?;
            }
            Found::SplitMany { count, first, rest } => {
                split(game, resolution, player, cards, count, (first, rest))?;
            }
            Found::TappedWithCounters { kind, count } => {
                zones::put_onto_battlefield_counted(game, player, cards, kind, count, true)?;
            }
            Found::OntoBattlefieldWithCounters { kind, count } => {
                zones::put_onto_battlefield_counted(game, player, cards, kind, count, false)?;
            }
            Found::OntoBattlefieldWithCounted { kind, count } => {
                found::enter_with_counted(run, player, cards, kind, *count)?;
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
            Found::ByType(places) => by_type(game, player, cards, &places)?,
            Found::RevealToHandOrGraveyard => {
                placed::to_hand_or_graveyard(game, resolution, player, cards)?;
            }
            Found::MayEnterElseHand(types) => {
                let may = Some(Filter::Types(types));
                library::battlefield_or_hand(game, resolution, player, cards, false, may)?;
            }
            Found::MayEnterTappedIfElseHand(condition)
            | Found::MayEnterInsteadOfHandIf(condition) => {
                for &slot in game.state.in_game_order(game.table, cards)?.iter() {
                    reveal::reveal(game, player, slot);
                }
                let eligible = !cards.is_empty() && run.scene().try_holds(condition)?;
                let (game, resolution) = run.resolving();
                let may = eligible.then_some(Filter::Any);
                let tapped = matches!(found, Found::MayEnterTappedIfElseHand(_));
                library::battlefield_or_hand(game, resolution, player, cards, tapped, may)?;
            }
            Found::EntersInsteadOfHandIf { condition, filter } => {
                enters_instead_of_hand(run, player, cards, condition, filter)?;
            }
            Found::ExileCounting { .. } | Found::ExileAll => {
                unreachable!("a search of several zones only")
            }
            Found::IntoGraveyard => {
                zones::move_all_by(game, player, cards, Zone::Graveyard, Reason::Effect)?;
            }
            Found::Exile => {
                zones::move_all_by(game, player, cards, Zone::Exile, Reason::Effect)?;
            }
            Found::ExileWithThis | Found::DifferentNamesExileWithThis => {
                exile_with_source(game, resolution, player, cards)?;
            }
            Found::ExileFaceDown => {
                // "Exile them in a face-down pile": a single card is only exiled face down.
                let piled = count > 1 && !cards.is_empty();
                exile_face_down_with_source(game, resolution, player, cards)?;
                if piled {
                    crate::interpret::note_guess_or_pile(run)?;
                }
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
    run.keep_found(all);
    Ok(found_by(run, found, all))
}

/// What a search that found `cards` hands to the instruction after it. One that puts them onto
/// the battlefield names only those that arrived: a card an effect kept out, or sent elsewhere
/// instead, is not the permanent a later "it" or delayed ability speaks of (see CR 603.7c).
pub(super) fn found_by<L: Layout>(
    run: &Run<'_, '_, L>,
    found: Found,
    cards: Bitboard<L::Slot>,
) -> Outcome<L> {
    let enters = matches!(
        found,
        Found::OntoBattlefield
            | Found::OntoBattlefieldWithoutShuffle
            | Found::ThatCardOntoBattlefield
            | Found::DifferentNamesOntoBattlefield
            | Found::OntoBattlefieldUpToTotal { .. }
            | Found::OntoBattlefieldAttachedToThis
            | Found::OntoBattlefieldAttachedToTarget
            | Found::OntoBattlefieldAttachedToPlayer(_)
            | Found::OntoBattlefieldTapped
            | Found::OntoBattlefieldTappedOneUnderYou
            | Found::TappedSharingLandType
            | Found::DifferentNamesOntoBattlefieldTapped
            | Found::OntoBattlefieldTappedWithoutShuffle
            | Found::TappedWithCounters { .. }
            | Found::OntoBattlefieldWithCounted { .. }
            | Found::OntoBattlefieldWithCounters { .. }
    );
    if enters {
        run.now_in(cards, Zone::Battlefield)
    } else {
        Outcome::acted_on(run.state(), cards)
    }
}
