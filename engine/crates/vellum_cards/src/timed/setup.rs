//! The starting position of a test.

use vellum_card::{
    Ability, Amount, CardDef, CounterKind, Filter, Players, Replaced, Rewrite, Seat, Subtype,
    TurnStep, Words,
};
use vellum_engine::CardTable;
use vellum_scenario::{Permanent, Scenario};
use vellum_scenario_types::{FILLER_LIBRARY, GameFormat};

use super::{Answer, Record, SeatName, Single, Verb};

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

/// The commander of a player whose test gives none, as `XMage`'s four-player Commander games
/// do: a Vellum Commander setup needs one. It has no rules text, and no test casts it.
const NO_COMMANDER: &str = "Isamaru, Hound of Konda";

fn leak<T>(items: Vec<T>) -> &'static [T] {
    Box::leak(items.into_boxed_slice())
}

/// An answer the setup used to order two replacements of a permanent's entering counters,
/// which the player then takes from the queues.
pub(super) type Used = (Seat, &'static str);

/// How `replacement` changes the number of `kind` counters put on a permanent its controller
/// controls.
fn modifier(def: &CardDef, kind: CounterKind) -> Option<Rewrite> {
    (def.faces.first()?.abilities.iter())
        .filter(|ability| ability.condition().is_none())
        .filter_map(Ability::replacement)
        .find_map(|r| match (r.replaces, r.rewrite) {
            (
                Replaced::Counters {
                    objects: &Filter::Whose(&Players::You),
                    kind: only,
                    by: None,
                    ..
                },
                rewrite @ (Rewrite::Multiply(_) | Rewrite::Plus(_)),
            ) if only.is_none_or(|only| only == kind) => Some(rewrite),
            _ => None,
        })
}

/// The counters a permanent of the setup entered with. `XMage` puts each permanent a test adds
/// onto the battlefield in turn, so a planeswalker or a permanent that "enters with" a fixed
/// number of counters gets them, changed by the replacements of the permanents its controller
/// had before it. When those add and multiply, the test's choice says which applies first
/// (see CR 616.1). `None` when the number is the one a scenario gives it anyway.
fn entering(
    def: &'static CardDef,
    earlier: &[&'static CardDef],
    choices: &[Answer],
    used: &mut Vec<Used>,
    seat: Seat,
) -> Option<(CounterKind, u8)> {
    let face = def.faces.first()?;
    let own = (face.abilities.iter())
        .filter(|ability| ability.condition().is_none())
        .filter_map(Ability::replacement)
        .find_map(|r| match (r.replaces, r.rewrite) {
            (Replaced::ThisEnters, Rewrite::EntersWithCounters(kind, &Amount::Fixed(n))) => {
                Some((kind, n))
            }
            _ => None,
        });
    // A Saga enters with one lore counter, which a scenario does not give it.
    let subtypes = face.subtypes.read(&Words::NONE);
    let lore = (subtypes.contains(Subtype::Saga)).then_some((CounterKind::Lore, 1));
    let own = own.or(lore);
    let (kind, base) = own.or(face.loyalty.map(|n| (CounterKind::Loyalty, n)))?;
    let mut modifiers: Vec<(&'static str, Rewrite)> = (earlier.iter())
        .filter_map(|other| Some((other.name, modifier(other, kind)?)))
        .collect();
    let adds = |rewrite: Rewrite| matches!(rewrite, Rewrite::Plus(_));
    if modifiers.iter().any(|m| adds(m.1)) && modifiers.iter().any(|m| !adds(m.1)) {
        let chosen = choices.iter().find_map(|answer| {
            let Answer::One(Single::Text(text)) = answer else {
                return None;
            };
            modifiers.iter().position(|m| m.0 == text.as_str())
        });
        if let Some(first) = chosen {
            let first = modifiers.remove(first);
            used.push((seat, first.0));
            modifiers.insert(0, first);
        }
    }
    let count = (modifiers.iter()).fold(base, |count, &(_, rewrite)| match rewrite {
        Rewrite::Multiply(by) => count.saturating_mul(by),
        Rewrite::Plus(more) => count.saturating_add(more),
        _ => count,
    });
    (own.is_some() || count != base).then_some((kind, count))
}

/// The scenario holding the test's setup, without actions. A scenario is data for constants,
/// so what it holds is leaked: a batch of tests leaks a few kilobytes for each.
pub(super) fn scenario(
    cards: &'static CardTable,
    record: &Record,
) -> Result<(Scenario, Vec<Used>), String> {
    let mut used = Vec::new();
    let name: &'static str = Box::leak(record.id.clone().into_boxed_str());
    // `XMage` starts a test as the first turn begins, so an ability that triggers at the first
    // main phase triggers in the test. A scenario starts in a step that has already begun, so
    // nothing triggers in that turn's upkeep.
    let mut scenario = Scenario::new(name).at(1, Seat::P0, TurnStep::Upkeep);
    if !(2..=4).contains(&record.seats) {
        return Err(format!("{} seats", record.seats));
    }
    if record.seats != 2 {
        scenario = scenario.seats(record.seats);
    }
    if record.commander {
        // Before the life totals, which the format replaces.
        scenario = scenario.format(GameFormat::Commander);
    }
    for (player, &life) in &record.life {
        scenario = scenario.life(player.seat(), life);
    }
    for player in [SeatName::A, SeatName::B, SeatName::C, SeatName::D] {
        let seat = player.seat();
        let [mut hand, mut graveyard, mut library, mut exile, mut command] =
            <[Vec<&'static str>; 5]>::default();
        // Every permanent in the test's order, and whether any needs more than its name.
        let mut permanents = Vec::new();
        let mut plain = true;
        let mut earlier = Vec::new();
        let choices = (record.answers.get(&player)).map_or(&[][..], |queues| &queues.choices);
        for entry in record.setup.iter().filter(|s| s.player == player) {
            let card = named(cards, record, &entry.card)
                .filter(|card| !card.token)
                .ok_or_else(|| format!("unknown card {}", entry.card))?
                .name;
            let zone = match entry.zone.as_str() {
                "hand" => &mut hand,
                "battlefield" => {
                    let def = cards.get(card);
                    for _ in 0..entry.count {
                        let mut permanent = Permanent::new(card);
                        if entry.tapped {
                            permanent = permanent.tapped();
                        }
                        if let Some(def) = def {
                            if let Some((kind, n)) =
                                entering(def, &earlier, choices, &mut used, seat)
                            {
                                permanent = permanent.counters(kind, n);
                            }
                            earlier.push(def);
                        }
                        plain &= permanent == Permanent::new(card);
                        permanents.push(permanent);
                    }
                    continue;
                }
                "graveyard" => &mut graveyard,
                "library" => &mut library,
                "exile" => &mut exile,
                "command" if record.commander => &mut command,
                zone => return Err(format!("cards in the {zone} zone")),
            };
            zone.extend((0..entry.count).map(|_| card));
        }
        if player.seat().get() >= record.seats {
            continue;
        }
        if record.commander && command.is_empty() {
            command.push(NO_COMMANDER);
        }
        // XMage puts each card it adds to a library on top of those before it.
        library.reverse();
        if !record.keep_library {
            library.extend(FILLER_LIBRARY.iter().cycle().take(FILLER_DEPTH));
        }
        if plain {
            let names = permanents.iter().map(|p| p.card).collect();
            scenario = scenario.battlefield(seat, leak(names));
        } else {
            scenario = scenario.permanents(seat, leak(permanents));
        }
        scenario = scenario
            .hand(seat, leak(hand))
            .graveyard(seat, leak(graveyard))
            .exile(seat, leak(exile))
            .command_zone(seat, leak(command))
            .library(seat, leak(library));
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
    Ok((scenario, used))
}
