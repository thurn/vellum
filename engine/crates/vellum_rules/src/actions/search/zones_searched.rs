//! A search of several zones at once ([`vellum_card::Effect::SearchZones`]), and the choice of
//! which of them to search.
//!
//! Implements: none. The enclosing module implements the rule on searching.

use vellum_card::{Amount, Found, Objects, Players, PutTo, prompt};

use super::found::{
    attach_to_target, enter_with_counted, exile_face_down_with_source, exile_with_source,
};
use super::placed::{exile_counting, shuffle_then_put_on_top, split};
use super::{each_fills_a_place, opponent_shuffles_in, searched, with_different_names, within};
use crate::actions::{reveal, shuffle};
use crate::bitboard::Bitboard;
use crate::card::{Prompt, Purpose, Stop};
use crate::filter::Filter;
use crate::game::Game;
use crate::ids::Seat;
use crate::interpret::choices;
use crate::interpret::{Outcome, Run};
use crate::layout::{Layout, Queue};
use crate::replacement::event::Reason;
use crate::resolution::Resolution;
use crate::state::{Zone, ZoneKey};
use crate::zones;
use crate::zones::library;

/// [`Effect::SearchZones`](vellum_card::Effect::SearchZones): "[Searcher] searches [owner]'s
/// [zones] for [count] [filter] cards", as Surgical Extraction searches "its owner's
/// graveyard, hand, and library". One pick covers every zone. The searcher looks at every card
/// of a hidden zone among them
/// ([CR 701.23a](https://yawgatog.com/resources/magic-rules/#R70123a)): "look at all cards in
/// that zone (even if it's a hidden zone)", and no other player sees them. With a quality
/// stated, they may find fewer or none
/// ([CR 701.23b](https://yawgatog.com/resources/magic-rules/#R70123b)): "that player isn't
/// required to find some or all of those cards even if they're present in that zone." That
/// leave is for hidden zones only: a search for one card (a `count` of exactly 1) must find a
/// match in a public zone ([`pick_or_must`]), as must one of each name ([`one_of_each`]). A
/// larger `count` is the search's "up to" or "any number", which may leave any card. Nothing
/// is revealed (CR 701.23e). A library searched is shuffled by its owner, whether or not
/// anything was found in it. The outcome is the cards found. With [`Found::ExileAll`] every
/// matching card in a public zone is found, and the searcher chooses only among those in
/// hidden zones.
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
    let amount = count;
    let count = run.scene().count_amount(amount)?;
    let (Some(searcher), Some(owner)) = (run.one(searcher), run.one(owner)) else {
        return Ok(Outcome::NOTHING);
    };
    let you = run.you();
    let cant_search_library =
        crate::continuous::rule_change::cant_search(run.game(), searcher, owner, you)?;
    let zones = if either && cant_search_library {
        zones_without_library(zones)
    } else if either {
        zones_to_search(run, searcher, zones)?
    } else {
        zones
    };
    let searching_library = !cant_search_library && zones.contains(&Zone::Library);
    if searching_library {
        run.note_library_searched();
    }
    let portion = if searching_library {
        crate::replacement::library_searched(run.game(), searcher, owner)?
    } else {
        None
    };
    let controlled = if searching_library {
        super::control::SearchControl::begin(run.game(), searcher, owner)?
    } else {
        None
    };
    let mut looked_through = Bitboard::EMPTY;
    for &zone in zones {
        if cant_search_library && zone == Zone::Library {
            continue;
        }
        let cards = run.state().zone(ZoneKey::Of(owner, zone));
        looked_through |= if zone == Zone::Library {
            within(cards, portion)
        } else {
            cards
        };
    }
    let candidates = run
        .scene()
        .passing(run.state().only_cards(looked_through), filter);
    // A card that an earlier search of the same instruction found and left there is not found again:
    // "for each tapped nonland permanent target opponent controls, search that player's library".
    let candidates = if found == Found::KeepWithoutShuffle {
        candidates & !run.scene().objects(Objects::Those)
    } else {
        candidates
    };
    let (game, resolution) = run.resolving();
    let s = &*game.state;
    let hidden = looked_through.filter(|slot| !s.object(slot).zone().is_public());
    zones::look_at(game, searcher, hidden);
    let limit = count.min(game.state.unstacked(candidates).count());
    let min = if filter == Filter::Any { limit } else { 0 };
    // The prompt says where the cards found go where that is exile, which a UI words as its
    // own browser (Arena's "Exile").
    let place = match found {
        Found::Exile
        | Found::ExileAll
        | Found::ExileWithThis
        | Found::ExileCounting { .. }
        | Found::ExileFaceDown => prompt::Place::Exile,
        Found::DifferentNamesOpponentSplit { .. }
        | Found::DifferentNamesOpponentSplitRestToHand { .. }
        | Found::DifferentNamesTargetSplitRestToHand { .. }
        | Found::DifferentNamesOpponentSplitToHand
        | Found::TappedSharingLandType
        | Found::DifferentNamesOntoBattlefieldTapped
        | Found::DifferentNamesOntoBattlefield
        | Found::OntoBattlefieldUpToTotal { .. }
        | Found::DifferentNamesRevealToHand
        | Found::RandomDistinctToHand { .. }
        | Found::DifferentQualityOpponentShuffles { .. }
        | Found::DifferentNamesExileWithThis
        | Found::DifferentNamesExileOpponentShuffles { .. }
        | Found::RevealOneOfEachToHand
        | Found::Sorted { .. }
        | Found::ByType(_)
        | Found::RevealToHandOrGraveyard
        | Found::MayEnterElseHand(_)
        | Found::MayEnterTappedIfElseHand(_)
        | Found::MayEnterInsteadOfHandIf(_)
        | Found::EntersInsteadOfHandIf { .. }
        | Found::TappedWithCounters { .. }
        | Found::OntoBattlefieldWithCounters { .. }
        | Found::OntoBattlefieldTappedWithoutShuffle
        | Found::OntoBattlefieldWithoutShuffle => unreachable!("library search only"),
        Found::KeepWithoutShuffle
        | Found::DifferentNamesOpponentShuffle { .. }
        | Found::OntoBattlefieldAttachedToThis
        | Found::OntoBattlefieldAttachedToTarget
        | Found::OntoBattlefieldAttachedToPlayer(_)
        | Found::ToHand
        | Found::ItToHand
        | Found::RevealToHand
        | Found::OntoBattlefield
        | Found::ThatCardOntoBattlefield
        | Found::OntoBattlefieldTapped
        | Found::OntoBattlefieldTappedOneUnderYou
        | Found::OneOfEach(_)
        | Found::Split { .. }
        | Found::SplitMany { .. }
        | Found::IntoGraveyard
        | Found::OntoBattlefieldWithCounted { .. }
        | Found::OnTopAfterShuffle
        | Found::RevealOnTopAfterShuffle => prompt::Place::None,
    };
    let prompt = Prompt::new(Purpose::Search)
        .most(u16::try_from(count).unwrap_or(u16::MAX))
        .places(place, prompt::Place::None);
    let cards = if let Found::DifferentNamesOpponentShuffle { .. } = found {
        resolution.described_by(filter, |resolution| {
            let prompt = Prompt::new(Purpose::SearchDifferentNames);
            let none = Bitboard::EMPTY;
            with_different_names(game, resolution, searcher, candidates, none, limit, prompt)
        })?
    } else if let (Found::OneOfEach(_), Filter::AnyOf(kinds)) = (found, filter) {
        // Only the "and/or" search puts its cards onto the battlefield: the shapes are those
        // `unsayable_search` lists.
        let and_or = matches!(found, Found::OneOfEach(PutTo::Battlefield { .. }));
        one_of_each(
            run,
            searcher,
            candidates,
            candidates & !hidden,
            and_or,
            kinds,
        )?
    } else if found == Found::ExileAll {
        // "All cards": only those in a hidden zone may be left (see CR 701.23b).
        let may_leave = candidates & hidden;
        let most = game.state.unstacked(may_leave).count();
        let found = resolution.described_by(filter, |resolution| {
            choices::pick_up_to(game, resolution, searcher, may_leave, 0, most, prompt)
        })?;
        found | (candidates & !hidden)
    } else {
        let due = if amount == Amount::Fixed(1) {
            candidates & !hidden
        } else {
            Bitboard::EMPTY
        };
        resolution.described_by(filter, |resolution| {
            let mut chosen = Bitboard::EMPTY;
            while game.state.unstacked(chosen).count() < limit {
                let left = candidates & !chosen;
                let picked = if game.state.unstacked(chosen).count() < min {
                    Some(choices::pick(game, resolution, searcher, left, prompt)?)
                } else {
                    pick_or_must(game, resolution, searcher, left, due, prompt)?
                };
                let Some(slot) = picked else { break };
                chosen.insert(slot);
            }
            Ok::<_, Stop>(chosen)
        })?
    };
    let (game, resolution) = run.resolving();
    let exiled = match controlled {
        Some(control) => control.finish_and_exile(game, resolution, searcher, cards)?,
        None => false,
    };
    if searching_library {
        searched(game, searcher, owner)?;
    }
    if exiled {
        if zones.contains(&Zone::Library)
            && !(either && cant_search_library)
            && found != Found::KeepWithoutShuffle
        {
            shuffle::shuffle(game, owner)?;
        }
        run.keep_found(Bitboard::EMPTY);
        return Ok(Outcome::NOTHING);
    }
    if let Found::DifferentNamesOpponentShuffle { to_library } = found {
        opponent_shuffles_in(run, searcher, cards, to_library)?;
    }
    if found == Found::OntoBattlefieldAttachedToTarget {
        attach_to_target(run, searcher, cards)?;
    }
    if let Found::OntoBattlefieldWithCounted { kind, count } = found {
        enter_with_counted(run, searcher, cards, kind, *count)?;
    }
    let (game, resolution) = run.resolving();
    match found {
        // All but `KeepWithoutShuffle` were done above, before the library is shuffled below. With
        // `KeepWithoutShuffle` the cards stay where they were found, and the instructions after
        // move them and shuffle, as Sphinx Ambassador's "Then that player shuffles" does.
        Found::DifferentNamesOpponentShuffle { .. }
        | Found::KeepWithoutShuffle
        | Found::OntoBattlefieldWithCounted { .. }
        | Found::OntoBattlefieldAttachedToTarget => {}
        Found::DifferentNamesOpponentSplit { .. }
        | Found::DifferentNamesOpponentSplitRestToHand { .. }
        | Found::DifferentNamesTargetSplitRestToHand { .. }
        | Found::DifferentNamesOpponentSplitToHand
        | Found::TappedSharingLandType
        | Found::DifferentNamesOntoBattlefieldTapped
        | Found::DifferentNamesOntoBattlefield
        | Found::OntoBattlefieldUpToTotal { .. }
        | Found::DifferentNamesRevealToHand
        | Found::RandomDistinctToHand { .. }
        | Found::DifferentQualityOpponentShuffles { .. }
        | Found::DifferentNamesExileWithThis
        | Found::DifferentNamesExileOpponentShuffles { .. }
        | Found::RevealOneOfEachToHand
        | Found::Sorted { .. }
        | Found::ByType(_)
        | Found::RevealToHandOrGraveyard
        | Found::MayEnterElseHand(_)
        | Found::MayEnterTappedIfElseHand(_)
        | Found::MayEnterInsteadOfHandIf(_)
        | Found::EntersInsteadOfHandIf { .. }
        | Found::TappedWithCounters { .. }
        | Found::OntoBattlefieldWithCounters { .. }
        | Found::OntoBattlefieldTappedWithoutShuffle
        | Found::OntoBattlefieldWithoutShuffle => unreachable!("library search only"),
        Found::OneOfEach(to) => library::put_to(game, searcher, cards, under_searcher(to))?,
        Found::Exile | Found::ExileAll => {
            zones::move_all_by(game, searcher, cards, Zone::Exile, Reason::Effect)?;
        }
        Found::ExileWithThis => exile_with_source(game, resolution, searcher, cards)?,
        Found::ExileCounting { from } => {
            let library = zones.contains(&Zone::Library).then_some(owner);
            let outcome = exile_counting(game, (searcher, owner), library, cards, from)?;
            run.keep_found(cards);
            return Ok(outcome);
        }
        Found::ExileFaceDown => {
            exile_face_down_with_source(game, resolution, searcher, cards)?;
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
        // The searcher controls what they found in another player's zones (see CR 110.2a).
        Found::OntoBattlefield | Found::ThatCardOntoBattlefield => {
            zones::put_onto_battlefield_under(game, searcher, cards, false)?;
        }
        Found::OntoBattlefieldTapped | Found::OntoBattlefieldTappedOneUnderYou => {
            zones::put_onto_battlefield_under(game, searcher, cards, true)?;
        }
        Found::OntoBattlefieldAttachedToThis => {
            zones::put_onto_battlefield_attached_to_source(game, resolution, searcher, cards)?;
        }
        Found::OntoBattlefieldAttachedToPlayer(_) => {
            unreachable!("a search of a library only")
        }
        Found::Split { first, rest } => {
            let to = (under_searcher(first), under_searcher(rest));
            split(game, resolution, searcher, cards, 1, to)?;
        }
        Found::SplitMany { count, first, rest } => {
            let to = (under_searcher(first), under_searcher(rest));
            split(game, resolution, searcher, cards, count, to)?;
        }
        Found::OnTopAfterShuffle | Found::RevealOnTopAfterShuffle => {
            let show = (found == Found::RevealOnTopAfterShuffle).then_some(searcher);
            let placed = shuffle_then_put_on_top(game, resolution, owner, cards, show)?;
            return Ok(Outcome::acted_on(game.state, placed));
        }
    }
    // "If you search your library this way, shuffle": a player who chose the library and can't
    // search it has not searched it (see CR 609.3).
    if zones.contains(&Zone::Library)
        && !(either && cant_search_library)
        && found != Found::KeepWithoutShuffle
    {
        shuffle::shuffle(game, owner)?;
    }
    run.keep_found(cards);
    Ok(super::found_by(run, found, cards))
}

/// The searcher controls what they put onto the battlefield from another player's zones, however
/// the cards found are divided (see CR 110.2a).
const fn under_searcher(to: PutTo) -> PutTo {
    if let PutTo::Battlefield { tapped } = to {
        PutTo::BattlefieldUnderYours { tapped }
    } else {
        to
    }
}

/// "A card named Magnifying Glass and/or a card named Thinking Cap": up to one card of
/// `candidates` for each of `kinds`, picked one at a time so that each fills a place of its own
/// ([`each_fills_a_place`]). The searcher may stop only when no card of `public` can fill a
/// place still open ([`pick_or_must`]). With `and_or`, "a card named X and/or a card named Y",
/// finding one of them is enough, so only the first pick can be due.
fn one_of_each<L: Layout>(
    run: &mut Run<'_, '_, L>,
    searcher: Seat,
    candidates: Bitboard<L::Slot>,
    public: Bitboard<L::Slot>,
    and_or: bool,
    kinds: &'static [Filter],
) -> Result<Bitboard<L::Slot>, Stop> {
    let groups: Vec<Bitboard<L::Slot>> = (kinds.iter())
        .map(|&kind| run.scene().passing(candidates, kind))
        .collect();
    let mut chosen = Bitboard::EMPTY;
    loop {
        let left = (candidates & !chosen).filter(|more| each_fills_a_place(&groups, chosen, more));
        if left.is_empty() {
            return Ok(chosen);
        }
        let most = groups.len()
            - usize::try_from(run.state().unstacked(chosen).count()).unwrap_or(groups.len());
        let prompt = Prompt::new(Purpose::SearchPair).most(u16::try_from(most).unwrap_or(u16::MAX));
        let (game, resolution) = run.resolving();
        let picked = resolution.described_by(Filter::AnyOf(kinds), |resolution| {
            let due = if and_or && !chosen.is_empty() {
                Bitboard::EMPTY
            } else {
                public
            };
            pick_or_must(game, resolution, searcher, left, due, prompt)
        })?;
        let Some(slot) = picked else {
            return Ok(chosen);
        };
        chosen.insert(slot);
    }
}

/// One more of the cards `left` that a search can find, or `None` to end it. The searcher may
/// end it only when none of them is in `due`, the matches in public zones
/// ([CR 701.23b](https://yawgatog.com/resources/magic-rules/#R70123b)): "If a player is
/// searching a hidden zone for cards with a stated quality ... that player isn't required to
/// find some or all of those cards". A hidden card still fills the place of a public one.
fn pick_or_must<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &mut Resolution<'_, L>,
    searcher: Seat,
    left: Bitboard<L::Slot>,
    due: Bitboard<L::Slot>,
    prompt: Prompt,
) -> Result<Option<L::Slot>, Stop> {
    if left.is_empty() {
        Ok(None)
    } else if (left & due).is_empty() {
        choices::pick_or_end(game, resolution, searcher, left, prompt)
    } else {
        choices::pick(game, resolution, searcher, left, prompt).map(Some)
    }
}

/// The zones that a player who can't search the library is left with, of those one of the choices of
/// [`zones_to_search`] offers (see [CR 608.2d]): "The player can’t choose an option that’s illegal
/// or impossible". So the library is not searched, and not shuffled either.
///
/// [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
fn zones_without_library(zones: &[Zone]) -> &'static [Zone] {
    if zones == [Zone::Hand, Zone::Library] {
        &[Zone::Hand]
    } else if zones.contains(&Zone::Hand) {
        &[Zone::Graveyard, Zone::Hand]
    } else {
        &[Zone::Graveyard]
    }
}

/// "Search your library and/or graveyard", "search your graveyard, hand and/or library": the
/// searcher says where before looking (see
/// [CR 608.2d](https://yawgatog.com/resources/magic-rules/#R6082d)): "the player announces
/// these while applying the effect." Every choice is offered, since the library is hidden.
/// Only a library searched is shuffled (see CR 701.23). With the hand among the zones, the
/// question is whether to search the library too: the searcher knows every card of the other
/// two, and need not find any.
#[cold]
#[inline(never)]
fn zones_to_search<L: Layout>(
    run: &mut Run<'_, '_, L>,
    searcher: Seat,
    zones: &[Zone],
) -> Result<&'static [Zone], Stop> {
    const TWO: &[u8] = &[
        Purpose::SEARCH_LIBRARY,
        Purpose::SEARCH_GRAVEYARD,
        Purpose::SEARCH_BOTH,
    ];
    const THREE: &[u8] = &[Purpose::SEARCH_HAND_GRAVEYARD, Purpose::SEARCH_ALL];
    const HAND: &[u8] = &[Purpose::SEARCH_HAND, Purpose::SEARCH_HAND_LIBRARY];
    let options = if zones == [Zone::Hand, Zone::Library] {
        HAND
    } else if zones.contains(&Zone::Hand) {
        debug_assert_eq!(zones, [Zone::Graveyard, Zone::Hand, Zone::Library]);
        THREE
    } else {
        debug_assert_eq!(zones, [Zone::Library, Zone::Graveyard]);
        TWO
    };
    let (game, resolution) = run.resolving();
    let prompt = Prompt::new(Purpose::SearchZone);
    let options = options.iter().copied();
    let chosen = choices::number_among(game, resolution, searcher, options, prompt)?;
    Ok(match chosen {
        Purpose::SEARCH_LIBRARY => &[Zone::Library],
        Purpose::SEARCH_GRAVEYARD => &[Zone::Graveyard],
        Purpose::SEARCH_HAND_GRAVEYARD => &[Zone::Graveyard, Zone::Hand],
        Purpose::SEARCH_ALL => &[Zone::Graveyard, Zone::Hand, Zone::Library],
        Purpose::SEARCH_HAND => &[Zone::Hand],
        Purpose::SEARCH_HAND_LIBRARY => &[Zone::Hand, Zone::Library],
        _ => &[Zone::Library, Zone::Graveyard],
    })
}
