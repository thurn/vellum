//! Opponent-controlled rule restrictions and opponent hexproof bypass:
//! - Ashiok, Dream Render: opponents' spells and abilities can't cause their controller to search
//!   their library ([CR 701.23], [CR 101.2]).
//! - Tamiyo, Collector of Tales: opponents' spells and abilities can't cause you to discard cards
//!   or sacrifice permanents ([CR 701.9], [CR 701.21], [CR 101.2]).
//! - Tomik, Distinguished Advokist: lands on the battlefield and land cards in graveyards can't
//!   be targeted by opponents' spells or abilities, and opponents can't play land cards from
//!   graveyards ([CR 115.1], [CR 101.2]).
//! - Kaya, Bane of the Dead: opponents and permanents opponents control with hexproof can be
//!   targeted by your spells and abilities as though they didn't have hexproof ([CR 702.11]).
//!
//! [CR 101.2]: https://yawgatog.com/resources/magic-rules/#R1012
//! [CR 115.1]: https://yawgatog.com/resources/magic-rules/#R1151
//! [CR 701.9]: https://yawgatog.com/resources/magic-rules/#R7019
//! [CR 701.21]: https://yawgatog.com/resources/magic-rules/#R70121
//! [CR 701.23]: https://yawgatog.com/resources/magic-rules/#R70123
//! [CR 702.11]: https://yawgatog.com/resources/magic-rules/#R70211

use vellum_scenario::prelude::{ME, P0, P1, Resolve, Scenario, THEM, TurnStep, Zone};
use vellum_scenario::{Action, Assertion};
use vellum_scenario_types::Player;

use crate::{names, props};

pub(super) const fn castable(
    player: Player,
    zone: Zone,
    card: &'static str,
    available: bool,
) -> Action {
    Action::assert(Assertion::CastAvailable {
        player: player.seat(),
        card,
        zone,
        available,
    })
}

const ASHIOK: &str = names::ASHIOK_DREAM_RENDER;
const KAYA: &str = names::KAYA_BANE_OF_THE_DEAD;
const TAMIYO: &str = names::TAMIYO_COLLECTOR_OF_TALES;
const TOMIK: &str = names::TOMIK_DISTINGUISHED_ADVOKIST;

const DOOMSDAY: &str = names::DOOMSDAY;
const TUTOR: &str = names::DEMONIC_TUTOR;
const MIND_ROT: &str = names::MIND_ROT;
const EDICT: &str = names::DIABOLIC_EDICT;
const STONE_RAIN: &str = names::STONE_RAIN;
const REGROWTH: &str = names::REGROWTH;
const CRUCIBLE: &str = names::CRUCIBLE_OF_WORLDS;
const LEYLINE: &str = names::LEYLINE_OF_SANCTITY;
const URIL: &str = names::URIL_THE_MISTSTALKER;
const BOLT: &str = names::LIGHTNING_BOLT;
const BEAR: &str = props::VANILLA.card;

pub const ASHIOK_SCENARIOS: &[Scenario] = &[
    Scenario::new("Ashiok stops an opponent's spell from causing them to search their library")
        .interaction(&[TUTOR])
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(P1, &[ASHIOK])
        .battlefield(P0, &[names::SWAMP, names::SWAMP])
        .hand(P0, &[TUTOR])
        .library(P0, &[names::PLAINS, names::ISLAND])
        .actions(&[
            ME.casts(TUTOR),
            Resolve,
            ME.has(Zone::Graveyard, TUTOR, 1),
            ME.has_cards(Zone::Hand, 0),
            ME.has_cards(Zone::Library, 2),
        ]),
    Scenario::new("Ashiok does not stop its controller from searching their library")
        .interaction(&[TUTOR])
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(P0, &[ASHIOK, names::SWAMP, names::SWAMP])
        .hand(P0, &[TUTOR])
        .library(P0, &[names::PLAINS, names::ISLAND])
        .actions(&[
            ME.casts(TUTOR),
            Resolve,
            ME.picks(names::PLAINS),
            ME.has(Zone::Hand, names::PLAINS, 1),
            ME.has_cards(Zone::Library, 1),
        ]),
    // Doomsday picks its five cards itself ("search your library and graveyard"). Under
    // Ashiok only the graveyard is searched: its one card goes on top of the library, and the
    // whole library is among the rest, which is exiled.
    Scenario::new("Ashiok stops Doomsday from finding cards in its controller's library")
        .interaction(&[DOOMSDAY])
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(P1, &[ASHIOK])
        .battlefield(P0, &[names::SWAMP, names::SWAMP, names::SWAMP])
        .hand(P0, &[DOOMSDAY])
        .graveyard(P0, &[names::PLAINS])
        .library(P0, &[names::ISLAND; 6])
        .actions(&[
            ME.casts(DOOMSDAY),
            Resolve,
            ME.library_top(&[names::PLAINS]),
            ME.has_cards(Zone::Library, 1),
            ME.has(Zone::Exile, names::ISLAND, 6),
            ME.life(10),
        ]),
];

pub const TAMIYO_SCENARIOS: &[Scenario] = &[
    Scenario::new("Tamiyo stops an opponent's spell from causing you to discard")
        .interaction(&[MIND_ROT])
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(P1, &[TAMIYO])
        .battlefield(P0, &[names::SWAMP, names::SWAMP, names::SWAMP])
        .hand(P0, &[MIND_ROT])
        .hand(P1, &[names::PLAINS, names::ISLAND])
        .actions(&[
            ME.casts(MIND_ROT),
            ME.targets_player(THEM),
            Resolve,
            THEM.has_cards(Zone::Hand, 2),
            THEM.has_cards(Zone::Graveyard, 0),
        ]),
    Scenario::new("Tamiyo stops an opponent's spell from causing you to sacrifice")
        .interaction(&[EDICT])
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(P1, &[TAMIYO, BEAR])
        .battlefield(P0, &[names::SWAMP, names::SWAMP])
        .hand(P0, &[EDICT])
        .actions(&[
            ME.casts(EDICT),
            ME.targets_player(THEM),
            Resolve,
            THEM.has(Zone::Battlefield, BEAR, 1),
            THEM.has(Zone::Graveyard, BEAR, 0),
        ]),
    Scenario::new("Tamiyo does not stop your own spell from causing you to discard")
        .interaction(&[MIND_ROT])
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(P0, &[TAMIYO, names::SWAMP, names::SWAMP, names::SWAMP])
        .hand(P0, &[MIND_ROT, names::PLAINS, names::ISLAND, names::FOREST])
        .actions(&[
            ME.casts(MIND_ROT),
            ME.targets_player(ME),
            Resolve,
            ME.picks(names::PLAINS),
            ME.picks(names::ISLAND),
            ME.has_cards(Zone::Hand, 1),
            ME.has(Zone::Graveyard, names::PLAINS, 1),
            ME.has(Zone::Graveyard, names::ISLAND, 1),
        ]),
];

pub const TOMIK_SCENARIOS: &[Scenario] = &[
    Scenario::new("Tomik stops opponents from targeting lands on the battlefield")
        .interaction(&[STONE_RAIN, BOLT])
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(P1, &[TOMIK, names::PLAINS])
        .battlefield(
            P0,
            &[
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
            ],
        )
        .hand(P0, &[STONE_RAIN, BOLT])
        .actions(&[
            castable(ME, Zone::Hand, STONE_RAIN, false),
            ME.casts(BOLT),
            ME.targets(TOMIK),
            Resolve,
            THEM.has(Zone::Graveyard, TOMIK, 1),
            castable(ME, Zone::Hand, STONE_RAIN, true),
        ]),
    Scenario::new("Tomik stops opponents from targeting land cards in graveyards")
        .interaction(&[REGROWTH, BOLT])
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(P1, &[TOMIK])
        .battlefield(P0, &[names::FOREST, names::FOREST, names::MOUNTAIN])
        .graveyard(P0, &[names::PLAINS])
        .hand(P0, &[REGROWTH, BOLT])
        .actions(&[
            castable(ME, Zone::Hand, REGROWTH, false),
            ME.casts(BOLT),
            ME.targets(TOMIK),
            Resolve,
            THEM.has(Zone::Graveyard, TOMIK, 1),
            castable(ME, Zone::Hand, REGROWTH, true),
        ]),
    Scenario::new("Tomik stops opponents from playing land cards from graveyards")
        .interaction(&[CRUCIBLE, BOLT])
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(P1, &[TOMIK])
        .battlefield(P0, &[CRUCIBLE, names::MOUNTAIN])
        .hand(P0, &[BOLT])
        .graveyard(P0, &[names::PLAINS])
        .actions(&[
            castable(ME, Zone::Graveyard, names::PLAINS, false),
            ME.casts(BOLT),
            ME.targets(TOMIK),
            Resolve,
            THEM.has(Zone::Graveyard, TOMIK, 1),
            ME.plays(names::PLAINS),
            ME.controls(names::PLAINS, 1),
        ]),
    Scenario::new("Tomik does not stop its controller from targeting lands")
        .interaction(&[STONE_RAIN])
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(
            P0,
            &[TOMIK, names::MOUNTAIN, names::MOUNTAIN, names::MOUNTAIN],
        )
        .battlefield(P1, &[names::PLAINS])
        .hand(P0, &[STONE_RAIN])
        .actions(&[
            ME.casts(STONE_RAIN),
            ME.targets(names::PLAINS),
            Resolve,
            THEM.has(Zone::Graveyard, names::PLAINS, 1),
        ]),
];

pub const KAYA_SCENARIOS: &[Scenario] = &[
    Scenario::new("Kaya lets your spells target an opponent with hexproof")
        .interaction(&[LEYLINE, BOLT])
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(P0, &[KAYA, names::MOUNTAIN])
        .battlefield(P1, &[LEYLINE])
        .hand(P0, &[BOLT])
        .actions(&[
            ME.casts(BOLT),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(17),
        ]),
    Scenario::new("Kaya lets your abilities target an opponent's creature with hexproof")
        .interaction(&[URIL])
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(P0, &[KAYA])
        .battlefield(P1, &[URIL, BEAR])
        .actions(&[
            ME.activates(KAYA, 1),
            ME.targets(URIL),
            Resolve,
            THEM.has(Zone::Exile, URIL, 1),
        ]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (ASHIOK, ASHIOK_SCENARIOS),
    (TAMIYO, TAMIYO_SCENARIOS),
    (TOMIK, TOMIK_SCENARIOS),
    (KAYA, KAYA_SCENARIOS),
];
