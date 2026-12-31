//! The Attraction decks of a scenario's players ([`Scenario::attractions`]).
//!
//! An Attraction the setup names on the battlefield or in exile is a card with an Astrotorium
//! back, as one that was opened there is, and no card of its owner's library. It is dealt into
//! their Attraction deck, under the cards the deck lists, and taken from there. It is the catalog's
//! first printing of its name, and the deck that is left is exactly the one the setup lists.

use vellum_card::{AttractionPrint, Supplement};
use vellum_engine::{CardTable, GameTable, Layout, Seat, State};
use vellum_scenario_types::{PlayerSetup, Setup};

use super::{matches_name, player_cards};

/// The first printing of the Attraction `name`, if it is one.
fn first_print(cards: &'static CardTable, name: &str) -> Option<AttractionPrint> {
    let index = (cards.attractions().iter()).position(|card| card.name == name)?;
    u16::try_from(index).ok().map(AttractionPrint)
}

/// The Attractions that the setup puts where only an opened one can be, with their printings.
fn placed(
    cards: &'static CardTable,
    player: &PlayerSetup,
) -> impl Iterator<Item = (&'static str, AttractionPrint)> {
    (player.battlefield.iter())
        .chain(
            player
                .permanents
                .iter()
                .filter(|b| !b.token)
                .map(|b| &b.card),
        )
        .chain(player.exile)
        .filter_map(move |&name| Some((name, first_print(cards, name)?)))
}

/// Every card the setup names for `player` that starts the game in their library.
pub(super) fn library_cards(cards: &'static CardTable, player: &PlayerSetup) -> Vec<&'static str> {
    let mut names: Vec<&'static str> = player_cards(player).collect();
    for (name, _) in placed(cards, player) {
        if let Some(at) = names.iter().position(|&known| known == name) {
            names.remove(at);
        }
    }
    names
}

/// The Attraction deck each player is dealt: the one the setup lists, over those it places.
pub(super) fn decks(
    cards: &'static CardTable,
    players: &[PlayerSetup],
) -> Vec<Vec<AttractionPrint>> {
    let mut decks = Vec::new();
    for player in players {
        let mut deck = player.supplement.attractions.to_vec();
        deck.extend(placed(cards, player).map(|(_, print)| print));
        decks.push(deck);
    }
    decks
}

/// [`decks`] as a table takes them, with the sticker sheets that each of `players` brings.
pub(super) fn supplements<'a>(
    decks: &'a [Vec<AttractionPrint>],
    players: &[PlayerSetup],
) -> Vec<Supplement<'a>> {
    (decks.iter().zip(players))
        .map(|(deck, player)| Supplement {
            attractions: deck,
            sheets: player.supplement.sheets,
        })
        .collect()
}

/// The card `name` that the setup places from under `player`'s Attraction deck.
pub(super) fn dealt_slot<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    name: &str,
) -> Option<L::Slot> {
    (s.attraction_deck(player).into_iter().rev()).find(|&slot| matches_name(s, t, slot, name))
}

/// The visits of each player whom the setup says has just rolled to visit their Attractions
/// ([`Scenario::visits`]). Their abilities go on the stack as a player next receives priority.
pub(super) fn visit<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    setup: &Setup,
) -> Result<(), vellum_engine::fixed::Full> {
    for (player, given) in setup.seated() {
        if let Some(result) = given.visits {
            let mut sink = vellum_engine::event::Sink::off();
            let mut game = vellum_engine::Game::new(s, t, &mut sink);
            vellum_engine::visit_attractions(&mut game, player, result)?;
        }
    }
    Ok(())
}
