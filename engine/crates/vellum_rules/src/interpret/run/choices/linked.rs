//! Choices that move cards and then act on what moved:
//! [`vellum_card::LinkedChoice`].
//!
//! Implements: none. Shuffling, revealing and moving belong to the actions and zones modules.

use vellum_card::{Filter, LinkedChoice, Players, Prompt, Purpose, Types};

use crate::actions::reveal::reveal;
use crate::actions::shuffle::shuffle_for_players;
use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::continuous::layers;
use crate::filter::Evaluate;
use crate::interpret::{Outcome, Run, choices};
use crate::layout::{Layout, Queue as _};
use crate::replacement::event::{self, Entry, Reason};
use crate::state::{Zone, ZoneKey};
use crate::zones;

/// The card types, in the order a player is asked about them
/// (see [CR 205.2a](https://yawgatog.com/resources/magic-rules/#R2052a)): "The card types are
/// artifact, battle, conspiracy, creature, dungeon, enchantment, instant, kindred, land,
/// phenomenon, plane, planeswalker, scheme, sorcery, and vanguard."
const CARD_TYPES: [Types; 9] = [
    Types::ARTIFACT,
    Types::BATTLE,
    Types::CREATURE,
    Types::ENCHANTMENT,
    Types::INSTANT,
    Types::KINDRED,
    Types::LAND,
    Types::PLANESWALKER,
    Types::SORCERY,
];

/// Carries out a [`vellum_card::ChoiceEffect::Linked`] choice.
pub(super) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    choice: LinkedChoice,
) -> Result<Outcome<L>, Stop> {
    match choice {
        LinkedChoice::ShuffleThenRevealOne { shuffled, matching } => {
            shuffle_then_reveal(run, *shuffled, matching)
        }
        LinkedChoice::ExileByCardType { player, zone } => exile_by_card_type(run, player, zone),
    }
}

/// Every permanent `shuffled` accepts goes to its owner's library at once, and every player
/// shuffles. Then each player one of whose nontoken permanents went there, in turn order,
/// reveals until a `matching` card (see CR 701.20a). Those cards enter at once under their
/// owners' control, and then each of those players puts the rest of what they revealed on the
/// bottom in a random order ([CR 101.4](https://yawgatog.com/resources/magic-rules/#R1014)):
/// "Then the actions happen simultaneously."
///
/// Out of line: a game without a card that says this never comes here.
#[cold]
#[inline(never)]
fn shuffle_then_reveal<L: Layout>(
    run: &mut Run<'_, '_, L>,
    shuffled: Filter,
    matching: Filter,
) -> Result<Outcome<L>, Stop> {
    let game = run.game();
    layers::refresh(game.state, game.table, game.sink)?;
    let battlefield = run.state().in_zone(Zone::Battlefield);
    let cards = run.scene().passing(battlefield, shuffled) & !run.game().sink.left_behind;
    // Read before they move: a card that has left is a new object (see CR 400.7).
    let mut owned = Vec::new();
    let mut tokens = Bitboard::EMPTY;
    let table = run.game().table;
    for &slot in run.state().in_game_order(table, cards)?.iter() {
        let s = run.state();
        if s.object(slot).is_token() {
            tokens.insert(slot);
        } else if let Some(owner) = s
            .object(slot)
            .owner()
            .or_else(|| s.controller_or_owner(slot))
        {
            owned.push((slot, owner));
        }
    }
    let you = run.you();
    if !cards.is_empty() {
        zones::move_all_by(run.game(), you, cards, Zone::Library, Reason::Effect)?;
    }
    let mut who = crate::PlayerSet::NOBODY;
    for (slot, owner) in owned {
        if run.state().object(slot).zone() == Zone::Library {
            who.insert(owner);
        }
    }
    let tokens = tokens & run.state().in_zone(Zone::Library);
    if !tokens.is_empty() {
        run.game().state.reclaim_tokens(tokens)?;
    }
    let everyone = run.scene().players(Players::EachPlayer);
    shuffle_for_players(run, everyone)?;

    let mut entering = Bitboard::EMPTY;
    // Shared by every player: with one library for all, the next player goes on past what the
    // last one revealed.
    let mut shown = Bitboard::EMPTY;
    let mut rest = Vec::new();
    for player in run.in_turn_order(Players::EachPlayer) {
        if !who.contains(player) {
            continue;
        }
        let (game, resolution) = run.resolving();
        layers::refresh(game.state, game.table, game.sink)?;
        let words = resolution.words(game);
        let mut passed = Bitboard::EMPTY;
        // Read the library anew for each card: revealing a card may fix which card it is.
        loop {
            let next =
                (game.state.library_cards_from_top(player)).find(|&slot| !shown.contains(slot));
            let Some(slot) = next else { break };
            reveal(game, player, slot);
            shown.insert(slot);
            if matching.matches_x(game.state, game.table, slot, you, &words, 0) {
                // A card of a shared library has no owner until a player takes it.
                if !game.state.has_owner(slot) {
                    game.state.claim(slot, player);
                }
                entering.insert(slot);
                break;
            }
            passed.insert(slot);
        }
        rest.push((player, passed));
    }
    if !entering.is_empty() {
        let game = run.game();
        let (to, reason) = (Zone::Battlefield, Reason::Effect);
        let (s, t, sink) = (&mut *game.state, game.table, &mut *game.sink);
        let entry = Entry::default();
        event::move_batch_by_owners(s, t, sink, you, entering, to, reason, entry)?;
    }
    for (player, passed) in rest {
        let passed = passed & run.state().in_zone(Zone::Library);
        if !passed.is_empty() {
            zones::library::put_on_bottom_in_random_order(run.game(), player, passed)?;
        }
    }
    Ok(run.now_in(entering, Zone::Battlefield))
}

/// "Choose up to one card of each card type in that zone and exile them all": the ability's
/// controller is asked once for each card type that some card not yet chosen has, and then the
/// chosen cards are exiled together
/// (see [CR 205.2b](https://yawgatog.com/resources/magic-rules/#R2052b)): "Such objects satisfy
/// the criteria for any effect that applies to any of their card types."
///
/// Out of line: a game without a card that says this never comes here.
#[cold]
#[inline(never)]
fn exile_by_card_type<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Players,
    zone: Zone,
) -> Result<Outcome<L>, Stop> {
    let owners = run.scene().players(player);
    if owners.is_empty() {
        return Ok(Outcome::NOTHING);
    }
    let mut within = Bitboard::EMPTY;
    for owner in owners.in_seat_order() {
        within |= run.state().zone(ZoneKey::Of(owner, zone));
    }
    let pool = run.state().only_cards(within);
    let you = run.you();
    let mut chosen = Bitboard::EMPTY;
    for kind in CARD_TYPES {
        let (game, resolution) = run.resolving();
        let candidates =
            (pool & !chosen).filter(|slot| game.state.types(game.table, slot).intersects(kind));
        if candidates.is_empty() {
            continue;
        }
        let prompt = Prompt::new(Purpose::Choose).most(1);
        if let Some(slot) = choices::pick_or_end(game, resolution, you, candidates, prompt)? {
            chosen.insert(slot);
        }
    }
    if chosen.is_empty() {
        return Ok(Outcome::NOTHING);
    }
    zones::move_all_by(run.game(), you, chosen, Zone::Exile, Reason::Effect)?;
    let exiled = chosen & run.state().in_zone(Zone::Exile);
    run.keep_exiled(exiled);
    Ok(run.now_in(chosen, Zone::Exile))
}
