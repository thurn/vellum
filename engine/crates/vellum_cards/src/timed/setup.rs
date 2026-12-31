//! The starting position of a test.

use vellum_card::{CardDef, Seat, TurnStep};
use vellum_engine::CardTable;
use vellum_scenario::{Permanent, Scenario};
use vellum_scenario_types::FILLER_LIBRARY;

use super::{Record, SeatName, Verb};

/// A card or token the test names, as the card table knows it.
#[derive(Clone, Copy)]
pub(super) struct Named {
    pub(super) name: &'static str,
    pub(super) token: bool,
}

/// Finds `name` in the card table; a face's name among the faces of the test's cards; or a
/// token one of them makes, which `XMage` calls "`Name` Token".
pub(super) fn named(cards: &'static CardTable, record: &Record, name: &str) -> Option<Named> {
    if let Some(def) = cards.get(name) {
        return Some(Named {
            name: def.name,
            token: false,
        });
    }
    let defs: Vec<&'static CardDef> = (record.setup.iter())
        .filter_map(|s| cards.get(&s.card))
        .collect();
    for def in &defs {
        if let Some(face) = def.faces.iter().find(|face| face.name == name) {
            return Some(Named {
                name: face.name,
                token: false,
            });
        }
    }
    let token = name.strip_suffix(" Token").unwrap_or(name);
    (defs.iter().flat_map(|def| def.tokens))
        .find(|def| def.name == token)
        .map(|def| Named {
            name: def.name,
            token: true,
        })
}

/// The filler cards under a test's own library cards. `XMage` deals each player a whole deck,
/// so its tests draw and mill without thought of running out, which the one filler card of a
/// Vellum scenario would.
const FILLER_DEPTH: usize = 20;

fn leak<T>(items: Vec<T>) -> &'static [T] {
    Box::leak(items.into_boxed_slice())
}

/// The scenario holding the test's setup, without actions. A scenario is data for constants,
/// so what it holds is leaked: a batch of tests leaks a few kilobytes for each.
pub(super) fn scenario(cards: &'static CardTable, record: &Record) -> Result<Scenario, String> {
    let early = |turn: u16, step: TurnStep| turn == 1 && step < TurnStep::PrecombatMain;
    let from_upkeep = record.actions.iter().any(|a| early(a.turn, a.step))
        || record
            .checks
            .iter()
            .any(|c| c.at.is_some_and(|at| early(at.turn, at.step)));
    let name: &'static str = Box::leak(record.id.clone().into_boxed_str());
    let mut scenario = Scenario::new(name).at(
        1,
        Seat::P0,
        if from_upkeep {
            TurnStep::Upkeep
        } else {
            TurnStep::PrecombatMain
        },
    );
    if !(2..=4).contains(&record.seats) {
        return Err(format!("{} seats", record.seats));
    }
    if record.seats != 2 {
        scenario = scenario.seats(record.seats);
    }
    for (player, &life) in &record.life {
        scenario = scenario.life(player.seat(), life);
    }
    for player in [SeatName::A, SeatName::B, SeatName::C, SeatName::D] {
        let seat = player.seat();
        let [
            mut hand,
            mut battlefield,
            mut graveyard,
            mut library,
            mut exile,
        ] = <[Vec<&'static str>; 5]>::default();
        let mut tapped = Vec::new();
        for entry in record.setup.iter().filter(|s| s.player == player) {
            let card = named(cards, record, &entry.card)
                .filter(|card| !card.token)
                .ok_or_else(|| format!("unknown card {}", entry.card))?
                .name;
            let zone = match entry.zone.as_str() {
                "hand" => &mut hand,
                "battlefield" if entry.tapped => {
                    tapped.extend((0..entry.count).map(|_| Permanent::new(card).tapped()));
                    continue;
                }
                "battlefield" => &mut battlefield,
                "graveyard" => &mut graveyard,
                "library" => &mut library,
                "exile" => &mut exile,
                zone => return Err(format!("cards in the {zone} zone")),
            };
            zone.extend((0..entry.count).map(|_| card));
        }
        if player.seat().get() >= record.seats {
            continue;
        }
        // XMage puts each card it adds to a library on top of those before it.
        library.reverse();
        if !record.keep_library {
            library.extend(FILLER_LIBRARY.iter().cycle().take(FILLER_DEPTH));
        }
        scenario = scenario
            .hand(seat, leak(hand))
            .battlefield(seat, leak(battlefield))
            .graveyard(seat, leak(graveyard))
            .exile(seat, leak(exile))
            .library(seat, leak(library));
        if !tapped.is_empty() {
            scenario = scenario.permanents(seat, leak(tapped));
        }
    }
    for action in &record.actions {
        let cards_named = [&action.card, &action.on_stack];
        for card in cards_named.into_iter().flatten() {
            // An ability may be activated from a token or a copy, which the setup never names.
            if named(cards, record, card).is_none() && action.verb == Verb::Cast {
                return Err(format!("unknown card {card}"));
            }
        }
    }
    Ok(scenario)
}
