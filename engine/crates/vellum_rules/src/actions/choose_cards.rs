//! A choice of several objects as an instruction is followed: "search your library and graveyard
//! for five cards", "any number of other creatures", "up to two creature cards with total mana value
//! 4 or less from your graveyard".
//!
//! Implements: none. The search module declares the rules of searching (CR 701.23).

use vellum_card::{Amount, Filter, Objects, PickLimit, Players, Quality, Zone as CardZone};

use crate::actions::search::{each_fills_a_place, searched};
use crate::bitboard::Bitboard;
use crate::card::{Prompt, Stop};
use crate::casting::targets::different::differ;
use crate::continuous::rule_change;
use crate::ids::Seat;
use crate::interpret::{Outcome, Run, choices};
use crate::layout::Layout;
use crate::replacement::library_searched;
use crate::state::{Zone, ZoneKey};
use crate::zones;

/// [`Effect::ChooseCards`](vellum_card::Effect::ChooseCards): "[Player] searches [zones] for
/// [count] cards", as Doomsday searches "your library and graveyard for five cards". The
/// player looks at the cards of a hidden zone among them
/// (see [CR 701.23a](https://yawgatog.com/resources/magic-rules/#R70123a)): "look at all cards in
/// that zone (even if it's a hidden zone)". With no quality stated, they must find as many as
/// there are up to `count` (see CR 701.23b), so the pick offers no end, and with no more than
/// that, all of them are found unasked. Nothing is revealed
/// (see [CR 701.23e](https://yawgatog.com/resources/magic-rules/#R70123e)): "If the effect that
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
    (limit, prompt): (PickLimit, Prompt),
) -> Result<Outcome<L>, Stop> {
    let count = run.scene().count_amount(count)?;
    let mut candidates = run.scene().objects(among);
    // "An opponent chooses": the controller says which one (see CR 608.2d).
    let chooser = if players == Players::EachOpponent {
        let you = run.you();
        choices::choose_a_player(run, you, players)?
    } else {
        run.one(players)
    };
    let Some(player) = chooser else {
        return Ok(Outcome::NOTHING);
    };
    if count == 0 {
        return Ok(Outcome::NOTHING);
    }
    // Players who share a graveyard choose from the same cards in turn, and a card that an
    // earlier player chose to move can't be chosen again (see CR 608.2e).
    let from_shared = from_shared_graveyard(run, among);
    if from_shared {
        for &(_, theirs) in run.shared_picks().iter() {
            candidates &= !theirs;
        }
    }
    // Doomsday's "Search your library and graveyard": a search of the player's own library,
    // whatever it finds. The player looks at the hidden cards even when there are no more than
    // `count` and all are found unasked (see CR 701.23a), so the player who then puts them in any
    // order knows them, in the game and in every world a search deals from it.
    if let Objects::CardsIn { players, zones } = among
        && zones.contains(&Zone::Library)
        && let Some(owner) = run.one(*players)
    {
        // See [CR 101.2](https://yawgatog.com/resources/magic-rules/#R1012): "When a rule or
        // effect allows or directs something to happen, and another effect states that it
        // can't happen, the 'can't' effect takes precedence." A player who can't search the
        // library finds nothing there, and hasn't searched it.
        let you = run.you();
        if rule_change::cant_search(run.game(), player, owner, you)? {
            candidates &= !run.state().zone(ZoneKey::Of(owner, Zone::Library));
        } else {
            let (game, _) = run.resolving();
            // One told to search only the top cards finds and sees none below them (see CR
            // 701.23f).
            if let Some(portion) = library_searched(game, player, owner)? {
                let library = game.state.zone(ZoneKey::Of(owner, Zone::Library));
                candidates &= !(library & !portion);
            }
            searched(game, player, owner)?;
        }
        let (game, _) = run.resolving();
        let s = &*game.state;
        let hidden = candidates.filter(|slot| !s.object(slot).zone().is_public());
        zones::look_at(game, player, hidden);
    }
    if candidates.is_empty() {
        return Ok(Outcome::NOTHING);
    }
    if let (PickLimit::OneOfEachInOrder, Objects::Matching(_, Filter::AnyOf(kinds))) =
        (limit, among)
    {
        return one_of_each_in_order(run, player, candidates, kinds, prompt);
    }
    if let (PickLimit::MostOfEach, Objects::Matching(_, Filter::AnyOf(kinds))) = (limit, among) {
        let outcome = most_of_each(run, player, candidates, kinds, prompt)?;
        if from_shared {
            run.shared_picks().push((player, outcome.objects));
        }
        return Ok(outcome);
    }
    if let PickLimit::OnePerValue(quality) = limit {
        return one_per_value(run, player, candidates, quality, prompt);
    }
    if limit.is_up_to() {
        let kinds = match (limit, among) {
            (PickLimit::OneOfEach, Objects::Matching(_, Filter::AnyOf(kinds))) => kinds,
            _ => &[],
        };
        return any_number(run, player, (candidates, kinds), count, (limit, prompt));
    }
    // Identical tokens may share a place, so it is the objects that are counted.
    if u64::from(count) >= run.state().each_token(candidates).count() {
        if from_shared {
            run.shared_picks().push((player, candidates));
        }
        return Ok(Outcome::acted_on(run.state(), candidates));
    }
    let you = run.you();
    let (game, resolution) = run.resolving();
    let s = &*game.state;
    let hidden = candidates.filter(|slot| !s.object(slot).zone().is_public());
    let from_hand = candidates.filter(|slot| s.object(slot).zone() != Zone::Hand);
    zones::look_at(game, player, hidden);
    let prompt = prompt.most(u16::try_from(count).unwrap_or(u16::MAX));
    // Another player's picks from their hand record the cards taken, not the candidates'
    // places: the controller may be asked something later, and a state dealt for them holds
    // other cards in that hand, which changes which ones are alike.
    let found = if player != you && from_hand.is_empty() {
        let mut found = Bitboard::EMPTY;
        while game.state.each_token(found).count() < u64::from(count)
            && !(candidates & !found).is_empty()
        {
            let left = candidates & !found;
            found.insert(choices::pick_shown(game, resolution, player, left, prompt)?);
        }
        found
    } else {
        choices::pick_up_to(game, resolution, player, candidates, count, count, prompt)?
    };
    if from_shared {
        run.shared_picks().push((player, found));
    }
    Ok(Outcome::acted_on(run.state(), found))
}

/// Whether `among` is a graveyard that every player shares, as in the shared-deck format.
pub(crate) fn from_shared_graveyard<L: Layout>(run: &Run<'_, '_, L>, among: Objects) -> bool {
    run.state().shares_zones()
        && matches!(
            among,
            Objects::InZoneOf {
                zone: CardZone::Graveyard,
                ..
            }
        )
}

/// For each kind, the player must pick one remaining candidate. See [CR 608.2c]: "The controller
/// of the spell or ability follows its instructions in the order written." An empty kind is
/// skipped (see [CR 609.3]): "it does only as much as possible." The run keeps all the picks
/// for the next instruction to act on together.
///
/// [CR 608.2c]: https://yawgatog.com/resources/magic-rules/#R6082c
/// [CR 609.3]: https://yawgatog.com/resources/magic-rules/#R6093
fn one_of_each_in_order<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Seat,
    candidates: Bitboard<L::Slot>,
    kinds: &[Filter],
    prompt: Prompt,
) -> Result<Outcome<L>, Stop> {
    let mut chosen = Bitboard::EMPTY;
    let mut picked = Vec::new();
    for &kind in kinds {
        let left = run.scene().passing(candidates & !chosen, kind);
        if left.is_empty() {
            continue;
        }
        let (game, resolution) = run.resolving();
        let slot = choices::pick(game, resolution, player, left, prompt.most(1))?;
        chosen.insert(slot);
        picked.push(slot);
    }
    run.picked(picked);
    Ok(Outcome::acted_on(run.state(), chosen))
}

/// A card for each of `kinds`, as many as can be filled at once, no card for two: one set,
/// picked a card at a time with no end offered. Each pick offers only the cards that leave
/// every card picked a kind of its own. Every such set extends to a largest one, since the sets
/// of cards that fill different kinds are a matroid, so the picks cannot fall short (see
/// [CR 609.3]): "it does only as much as possible."
///
/// [CR 609.3]: https://yawgatog.com/resources/magic-rules/#R6093
#[cold]
#[inline(never)]
pub(crate) fn most_of_each<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Seat,
    candidates: Bitboard<L::Slot>,
    kinds: &[Filter],
    prompt: Prompt,
) -> Result<Outcome<L>, Stop> {
    let groups: Vec<Bitboard<L::Slot>> = (kinds.iter())
        .map(|&kind| run.scene().passing(candidates, kind))
        .collect();
    let mut most = Bitboard::EMPTY;
    for slot in run.state().unstacked(candidates).sorted(|slot| slot) {
        if each_fills_a_place(&groups, most, slot) {
            most.insert(slot);
        }
    }
    let (game, resolution) = run.resolving();
    let mut chosen = Bitboard::EMPTY;
    let mut picked = Vec::new();
    while game.state.unstacked(chosen).count() < game.state.unstacked(most).count() {
        let offered = candidates
            .filter(|more| !chosen.contains(more) && each_fills_a_place(&groups, chosen, more));
        let left = u16::try_from(
            game.state.unstacked(most).count() - game.state.unstacked(chosen).count(),
        )
        .unwrap_or(u16::MAX);
        let slot = choices::pick(game, resolution, player, offered, prompt.most(left))?;
        chosen.insert(slot);
        picked.push(slot);
    }
    run.picked(picked);
    Ok(Outcome::acted_on(run.state(), chosen))
}

/// "For each different [quality] among [candidates], choose one with that [quality]"
/// ([`PickLimit::OnePerValue`]): `player` picks until every value has an object, and can't end
/// before. An object that alone has its value is taken without asking.
fn one_per_value<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Seat,
    candidates: Bitboard<L::Slot>,
    quality: Quality,
    prompt: Prompt,
) -> Result<Outcome<L>, Stop> {
    let (game, resolution) = run.resolving();
    // An object that alone has its value has to be taken, so it isn't asked about. A stack of
    // tokens shares one place, and a pick splits off the one that its value takes.
    let (s, t) = (&*game.state, game.table);
    let alone = candidates.filter(|a| {
        candidates.all(|b| a == b || differ(s, t, quality, a, b))
            && s.each_token(Bitboard::single(a)).count() == 1
    });
    let mut picked: Vec<L::Slot> = alone.one_per_stack().fold(Vec::new(), |mut picked, slot| {
        picked.push(slot);
        picked
    });
    let mut left = candidates.filter(|slot| !alone.contains(slot));
    while !left.is_empty() {
        // The first object of each value left, to count the picks still to make.
        let (s, t) = (&*game.state, game.table);
        let firsts = left
            .one_per_stack()
            .fold(Vec::new(), |mut firsts: Vec<L::Slot>, slot| {
                if (firsts.iter()).all(|&first| differ(s, t, quality, first, slot)) {
                    firsts.push(slot);
                }
                firsts
            });
        let prompt = prompt.most(u16::try_from(firsts.len()).unwrap_or(u16::MAX));
        let slot = choices::pick(game, resolution, player, left, prompt)?;
        left.remove(slot);
        let (s, t) = (&*game.state, game.table);
        left = left.filter(|other| differ(s, t, quality, slot, other));
        picked.push(slot);
    }
    let chosen = picked.iter().copied().collect();
    run.picked(picked);
    Ok(Outcome::acted_on(run.state(), chosen))
}

/// "Any number of [candidates]", up to `count`, none included (see [CR 107.1c]): `player` picks
/// them one at a time, and may end at each pick. The run keeps the order they were chosen in, for
/// an instruction that acts on one after another ([`Run::picked`]).
///
/// With a total ([`PickLimit::UpToTotal`]), each pick offers only the candidates whose number still
/// fits beside those picked, and with none left the player is asked no more. With one of each
/// kind ([`PickLimit::OneOfEach`]), each pick offers only the candidates that leave every card
/// picked a kind of its own. With different names ([`PickLimit::DifferentNames`]), each pick offers
/// only the named objects that share no name with one picked (see CR 201.2b).
///
/// [CR 107.1c]: https://yawgatog.com/resources/magic-rules/#R1071c
fn any_number<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Seat,
    (candidates, kinds): (Bitboard<L::Slot>, &[Filter]),
    count: u32,
    (limit, prompt): (PickLimit, Prompt),
) -> Result<Outcome<L>, Stop> {
    // The cards of each kind, of which one card of each is taken.
    let groups: Vec<Bitboard<L::Slot>> = (kinds.iter())
        .map(|&kind| run.scene().passing(candidates, kind))
        .collect();
    // What the numbers of the cards picked may add up to, settled before the first pick.
    let total = if let PickLimit::UpToTotal(stat, total) = limit {
        Some((stat, run.scene().count_amount(*total)?))
    } else {
        None
    };
    let (game, resolution) = run.resolving();
    // Identical tokens may share a place, and each pick takes one of them.
    let held = u32::try_from(game.state.each_token(candidates).count()).unwrap_or(u32::MAX);
    let most = count.min(held);
    let most = match limit {
        PickLimit::Payable(each) => {
            crate::casting::payment::most_payable(game.state, game.table, player, *each, most)?
        }
        PickLimit::Exactly
        | PickLimit::UpTo
        | PickLimit::UpToTotal(..)
        | PickLimit::OneOfEach
        | PickLimit::DifferentNames
        | PickLimit::OneOfEachInOrder
        | PickLimit::Distinct(_)
        | PickLimit::OnePerValue(_)
        | PickLimit::MostOfEach => most,
    };
    let shown = u16::try_from(most).unwrap_or(u16::MAX);
    let prompt = prompt.most(shown);
    let mut picked = Vec::new();
    let mut left = candidates;
    if limit == PickLimit::DifferentNames || limit == PickLimit::Distinct(Quality::Name) {
        let (s, t) = (&*game.state, game.table);
        left = left.filter(|slot| !s.copiable(slot).name(t).is_empty());
    }
    let mut spent = 0_i64;
    // No question is asked while there is nothing to pick.
    while !left.is_empty() && (picked.len() as u64) < u64::from(most) {
        if let Some((stat, total)) = total {
            let (s, t) = (&*game.state, game.table);
            left = left.filter(|slot| {
                spent.saturating_add(s.filter_stat(t, slot, stat)) <= i64::from(total)
            });
            if left.is_empty() {
                break;
            }
        }
        if !groups.is_empty() {
            let chosen: Bitboard<L::Slot> = picked.iter().copied().collect();
            left = left.filter(|more| each_fills_a_place(&groups, chosen, more));
            if left.is_empty() {
                break;
            }
        }
        let Some(slot) = choices::pick_or_end(game, resolution, player, left, prompt)? else {
            break;
        };
        if let Some((stat, _)) = total {
            spent = spent.saturating_add(game.state.filter_stat(game.table, slot, stat));
        }
        // A pick from a stack of tokens is a token split from it, and the stack is still there.
        left.remove(slot);
        let distinct = match limit {
            PickLimit::DifferentNames => Some(Quality::Name),
            PickLimit::Distinct(quality) => Some(quality),
            PickLimit::Exactly
            | PickLimit::UpTo
            | PickLimit::UpToTotal(..)
            | PickLimit::OneOfEach
            | PickLimit::OneOfEachInOrder
            | PickLimit::MostOfEach
            | PickLimit::OnePerValue(_)
            | PickLimit::Payable(_) => None,
        };
        if let Some(quality) = distinct {
            let (s, t) = (&*game.state, game.table);
            left = left.filter(|other| differ(s, t, quality, slot, other));
        }
        picked.push(slot);
    }
    let chosen = picked.iter().copied().collect();
    run.picked(picked);
    Ok(Outcome::acted_on(run.state(), chosen))
}
