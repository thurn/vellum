//! "You can cast only one more spell this turn." ([`vellum_card::Governed::MoreSpellsThisTurn`])
//! and "When the twelfth hour counter is put on this artifact"
//! ([`vellum_card::TriggerEvent::CounterThreshold`]).

use vellum_engine::TurnStep;
use vellum_engine::state::{CounterKind, Zone};
use vellum_scenario::prelude::{Action, Assertion};
use vellum_scenario::{P0, P1, Permanent, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to, stack};

use crate::names;

const FEAT: &str = names::IRENCRAG_FEAT;
const BOLT: &str = names::LIGHTNING_BOLT;
const MOUNTAIN: &str = names::MOUNTAIN;
const CLOCK: &str = names::MIDNIGHT_CLOCK;
const ISLAND: &str = names::ISLAND;
const HOUR: CounterKind = CounterKind::Hour;

/// Whether `player` can cast the Lightning Bolt in their hand now.
const fn can_bolt(player: Player, available: bool) -> Action {
    Action::assert(Assertion::CastAvailable {
        player: player.seat(),
        zone: Zone::Hand,
        card: BOLT,
        available,
    })
}

/// The Feat adds {R}{R}{R}{R}{R}{R}{R}, which pays for every spell cast after it.
pub const ONE_MORE: &[Scenario] = &[
    // Ruling: "Irencrag Feat's effect doesn't care how many spells you've cast so far in the
    // turn. You can cast only one more."
    Scenario::new("Irencrag Feat allows one more spell after a spell cast before it")
        .interaction(&[BOLT])
        .battlefield(P0, &[MOUNTAIN; 5])
        .hand(P0, &[BOLT, BOLT, BOLT, FEAT])
        .actions(&[
            ME.casts(BOLT),
            ME.targets_player(THEM),
            Resolve,
            ME.casts(FEAT),
            Resolve,
            can_bolt(ME, true),
            ME.casts(BOLT),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(14),
            can_bolt(ME, false),
        ]),
    Scenario::new("A second Irencrag Feat is the one more spell the first allows")
        .interaction(&[BOLT])
        .battlefield(P0, &[MOUNTAIN; 4])
        .hand(P0, &[BOLT, FEAT, FEAT])
        .actions(&[
            ME.casts(FEAT),
            Resolve,
            ME.casts(FEAT),
            Resolve,
            can_bolt(ME, false),
        ]),
    Scenario::new("Irencrag Feat's limit ends with the turn")
        .interaction(&[BOLT])
        .battlefield(P0, &[MOUNTAIN; 4])
        .hand(P0, &[BOLT, BOLT, FEAT])
        .actions(&[
            ME.casts(FEAT),
            Resolve,
            ME.casts(BOLT),
            ME.targets_player(THEM),
            Resolve,
            can_bolt(ME, false),
            advance_to(3, TurnStep::PrecombatMain),
            can_bolt(ME, true),
        ]),
    Scenario::new("Irencrag Feat does not limit an opponent")
        .interaction(&[BOLT])
        .battlefield(P0, &[MOUNTAIN; 4])
        .battlefield(P1, &[MOUNTAIN])
        .hand(P0, &[BOLT, FEAT])
        .hand(P1, &[BOLT])
        .actions(&[
            ME.casts(FEAT),
            Resolve,
            ME.casts(BOLT),
            ME.targets_player(THEM),
            THEM.casts(BOLT),
            THEM.targets_player(ME),
            Resolve,
            ME.life(17),
        ]),
];

/// The Clock's second ability, {2}{U}, puts an hour counter on it.
pub const TWELFTH: &[Scenario] = &[
    Scenario::new("The twelfth hour counter gives a new hand of seven and exiles Midnight Clock")
        .permanents(P0, &[Permanent::new(CLOCK).counters(HOUR, 11)])
        .battlefield(P0, &[ISLAND; 3])
        .hand(P0, &[ISLAND])
        .graveyard(P0, &[ISLAND, ISLAND])
        .library(P0, &[ISLAND; 10])
        .actions(&[
            ME.activates(CLOCK, 1),
            Resolve,
            ME.counters(CLOCK, HOUR, 12),
            stack(1),
            Resolve,
            ME.has_cards(Zone::Hand, 7),
            ME.has_cards(Zone::Graveyard, 0),
            ME.has_cards(Zone::Library, 6),
            ME.has(Zone::Exile, CLOCK, 1),
        ]),
    Scenario::new("The eleventh hour counter does not make Midnight Clock trigger")
        .permanents(P0, &[Permanent::new(CLOCK).counters(HOUR, 10)])
        .battlefield(P0, &[ISLAND; 3])
        .actions(&[
            ME.activates(CLOCK, 1),
            Resolve,
            ME.counters(CLOCK, HOUR, 11),
            stack(0),
        ]),
    // Ruling: it triggers "if it had fewer than twelve counters on it before those counters were
    // put on it and it has twelve or more counters on it after."
    Scenario::new("The thirteenth hour counter does not make Midnight Clock trigger")
        .permanents(P0, &[Permanent::new(CLOCK).counters(HOUR, 12)])
        .battlefield(P0, &[ISLAND; 3])
        .actions(&[
            ME.activates(CLOCK, 1),
            Resolve,
            ME.counters(CLOCK, HOUR, 13),
            stack(0),
        ]),
    // Ruling: "If Midnight Clock leaves the battlefield while its last ability is on the stack, it
    // won't be exiled."
    Scenario::new("Midnight Clock destroyed in response is not exiled")
        .interaction(&[names::DISENCHANT])
        .permanents(P0, &[Permanent::new(CLOCK).counters(HOUR, 11)])
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND, names::PLAINS, names::PLAINS])
        .hand(P0, &[names::DISENCHANT])
        .library(P0, &[ISLAND; 10])
        .actions(&[
            ME.activates(CLOCK, 1),
            Resolve,
            stack(1),
            ME.casts(names::DISENCHANT),
            Resolve,
            ME.has(Zone::Graveyard, CLOCK, 1),
            Resolve,
            ME.has_cards(Zone::Hand, 7),
            ME.has(Zone::Exile, CLOCK, 0),
        ]),
    Scenario::new("Two hour counters at once that pass twelve make Midnight Clock trigger once")
        .interaction(&[names::DOUBLING_SEASON])
        .permanents(P0, &[Permanent::new(CLOCK).counters(HOUR, 11)])
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND, names::DOUBLING_SEASON])
        .library(P0, &[ISLAND; 10])
        .actions(&[
            ME.activates(CLOCK, 1),
            Resolve,
            ME.counters(CLOCK, HOUR, 13),
            stack(1),
            Resolve,
            ME.has_cards(Zone::Hand, 7),
            ME.has(Zone::Exile, CLOCK, 1),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(FEAT, ONE_MORE), (CLOCK, TWELFTH)];
