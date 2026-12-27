//! Dragon bonus on the stack and on entering: Dragonlord's Prerogative, Orator of Ojutai and
//! Scaleguard Sentinels ([CR 601.2i], [CR 603.4], [CR 614.1c], [CR 707.10]).
//!
//! [CR 601.2i]: https://yawgatog.com/resources/magic-rules/#R6012i
//! [CR 603.4]: https://yawgatog.com/resources/magic-rules/#R6034
//! [CR 614.1c]: https://yawgatog.com/resources/magic-rules/#R6141c
//! [CR 707.10]: https://yawgatog.com/resources/magic-rules/#R70710

use vellum_engine::state::CounterKind;
use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use super::{COUNTERSPELL, DRAGON, FORK, ISLAND, MOUNTAIN, reveals_for};
use crate::names;

const PREROGATIVE: &str = names::DRAGONLORDS_PREROGATIVE;
const ORATOR: &str = names::ORATOR_OF_OJUTAI;
const SENTINELS: &str = names::SCALEGUARD_SENTINELS;
const OUTCAST: &str = names::CHANGELING_OUTCAST;
const PLAINS: &str = names::PLAINS;
const FOREST: &str = names::FOREST;
const SWAMP: &str = names::SWAMP;
const MURDER: &str = names::MURDER;
const WASH_AWAY: &str = names::WASH_AWAY;
const REANIMATE: &str = names::REANIMATE;
const LURRUS: &str = names::LURRUS_OF_THE_DREAM_DEN;
const BOND: &str = names::ELEMENTAL_BOND;

const PREROGATIVE_SETUP: Scenario = Scenario::setup()
    .battlefield(P0, &[ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND])
    .library(P0, &[ISLAND, ISLAND, ISLAND, ISLAND, ISLAND])
    .battlefield(P1, &[ISLAND, ISLAND])
    .hand(P1, &[COUNTERSPELL]);

/// "If you revealed a Dragon card or controlled a Dragon as you cast this spell, this spell
/// can't be countered."
pub(super) const PREROGATIVE_SCENARIOS: &[Scenario] = &[
    PREROGATIVE_SETUP
        .titled("Dragonlord's Prerogative can't be countered when a Dragon card was revealed")
        .interaction(&[DRAGON])
        .hand(P0, &[PREROGATIVE, DRAGON])
        .actions(&[
            reveals_for(PREROGATIVE),
            THEM.casts(COUNTERSPELL),
            Resolve,
            ME.has_cards(Zone::Hand, 5),
        ]),
    PREROGATIVE_SETUP
        .titled("Dragonlord's Prerogative can't be countered when you controlled a Dragon")
        .interaction(&[DRAGON])
        .battlefield(
            P0,
            &[ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, DRAGON],
        )
        .hand(P0, &[PREROGATIVE])
        .actions(&[
            ME.casts(PREROGATIVE),
            THEM.casts(COUNTERSPELL),
            Resolve,
            ME.has_cards(Zone::Hand, 4),
        ]),
    PREROGATIVE_SETUP
        .titled("Dragonlord's Prerogative still can't be countered if the Dragon dies in response")
        .interaction(&[DRAGON, MURDER])
        .battlefield(
            P0,
            &[ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, DRAGON],
        )
        .hand(P0, &[PREROGATIVE])
        .battlefield(P1, &[ISLAND, ISLAND, SWAMP, SWAMP, SWAMP])
        .hand(P1, &[COUNTERSPELL, MURDER])
        .actions(&[
            ME.casts(PREROGATIVE),
            THEM.casts(MURDER),
            Resolve,
            ME.passes(),
            THEM.casts(COUNTERSPELL),
            Resolve,
            ME.has_cards(Zone::Hand, 4),
        ]),
    PREROGATIVE_SETUP
        .titled("Dragonlord's Prerogative can be countered with neither reveal nor Dragon")
        .interaction(&[DRAGON])
        .battlefield(P1, &[ISLAND, ISLAND, DRAGON])
        .hand(P0, &[PREROGATIVE])
        .actions(&[
            ME.casts(PREROGATIVE),
            THEM.casts(COUNTERSPELL),
            ME.has_cards(Zone::Hand, 0),
        ]),
    PREROGATIVE_SETUP
        .titled("A copy of a Dragonlord's Prerogative without a reveal can be countered")
        .interaction(&[OUTCAST, FORK, WASH_AWAY])
        .battlefield(
            P0,
            &[
                ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, MOUNTAIN, MOUNTAIN, MOUNTAIN,
                MOUNTAIN, MOUNTAIN, MOUNTAIN, OUTCAST,
            ],
        )
        .hand(P0, &[PREROGATIVE, FORK])
        .battlefield(P1, &[ISLAND])
        .hand(P1, &[WASH_AWAY])
        .library(
            P0,
            &[
                ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND,
            ],
        )
        .actions(&[
            ME.casts(PREROGATIVE),
            ME.casts(FORK),
            THEM.casts(WASH_AWAY),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.has_cards(Zone::Hand, 4),
        ]),
];

const ORATOR_SETUP: Scenario = Scenario::setup()
    .battlefield(P0, &[PLAINS, PLAINS])
    .library(P0, &[PLAINS, PLAINS]);

/// "When this creature enters, if you revealed a Dragon card or controlled a Dragon as you cast
/// this spell, draw a card."
pub(super) const ORATOR_SCENARIOS: &[Scenario] = &[
    ORATOR_SETUP
        .titled("Orator of Ojutai draws when a Dragon card was revealed")
        .interaction(&[DRAGON])
        .hand(P0, &[ORATOR, DRAGON])
        .actions(&[
            reveals_for(ORATOR),
            Resolve,
            stack(1),
            Resolve,
            ME.controls(ORATOR, 1),
            ME.has_cards(Zone::Hand, 2),
        ]),
    ORATOR_SETUP
        .titled("Orator of Ojutai draws when you controlled a Dragon as you cast it")
        .interaction(&[DRAGON])
        .battlefield(P0, &[PLAINS, PLAINS, DRAGON])
        .hand(P0, &[ORATOR])
        .actions(&[
            ME.casts(ORATOR),
            Resolve,
            stack(1),
            Resolve,
            ME.has_cards(Zone::Hand, 1),
        ]),
    ORATOR_SETUP
        .titled("Orator of Ojutai still draws if the Dragon is removed before it enters")
        .interaction(&[DRAGON, MURDER])
        .battlefield(P0, &[PLAINS, PLAINS, DRAGON])
        .hand(P0, &[ORATOR])
        .battlefield(P1, &[SWAMP, SWAMP, SWAMP])
        .hand(P1, &[MURDER])
        .actions(&[
            ME.casts(ORATOR),
            THEM.casts(MURDER),
            Resolve,
            stack(1),
            Resolve,
            ME.has_cards(Zone::Hand, 1),
        ]),
    ORATOR_SETUP
        .titled("Orator of Ojutai does not trigger with neither reveal nor Dragon")
        .interaction(&[DRAGON])
        .battlefield(P1, &[DRAGON])
        .hand(P0, &[ORATOR])
        .actions(&[
            ME.casts(ORATOR),
            Resolve,
            stack(0),
            ME.has_cards(Zone::Hand, 0),
        ]),
    Scenario::new("Reanimated Orator of Ojutai does not trigger even if you control a Dragon")
        .interaction(&[DRAGON, REANIMATE])
        .battlefield(P0, &[DRAGON, SWAMP])
        .hand(P0, &[REANIMATE])
        .graveyard(P0, &[ORATOR])
        .library(P0, &[PLAINS, PLAINS])
        .actions(&[
            ME.casts(REANIMATE),
            Resolve,
            stack(0),
            ME.controls(ORATOR, 1),
            ME.has_cards(Zone::Hand, 0),
        ]),
    Scenario::new("Orator of Ojutai cast from the graveyard gets the Dragon bonus")
        .interaction(&[DRAGON, LURRUS])
        .battlefield(P0, &[LURRUS, DRAGON, PLAINS, PLAINS])
        .graveyard(P0, &[ORATOR])
        .library(P0, &[PLAINS, PLAINS])
        .actions(&[
            ME.casts(ORATOR),
            Resolve,
            stack(1),
            Resolve,
            ME.has_cards(Zone::Hand, 1),
        ]),
];

const SENTINELS_SETUP: Scenario = Scenario::setup().battlefield(P0, &[FOREST, FOREST]);

/// "This creature enters with a +1/+1 counter on it if you revealed a Dragon card or controlled a
/// Dragon as you cast this spell."
pub(super) const SENTINELS_SCENARIOS: &[Scenario] = &[
    SENTINELS_SETUP
        .titled("Scaleguard Sentinels enters with a +1/+1 counter when a Dragon card was revealed")
        .interaction(&[DRAGON])
        .hand(P0, &[SENTINELS, DRAGON])
        .actions(&[
            reveals_for(SENTINELS),
            Resolve,
            ME.counters(SENTINELS, CounterKind::PlusOne, 1),
        ]),
    SENTINELS_SETUP
        .titled("Scaleguard Sentinels enters with a +1/+1 counter when you controlled a Dragon")
        .interaction(&[DRAGON])
        .battlefield(P0, &[FOREST, FOREST, DRAGON])
        .hand(P0, &[SENTINELS])
        .actions(&[
            ME.casts(SENTINELS),
            Resolve,
            ME.counters(SENTINELS, CounterKind::PlusOne, 1),
        ]),
    SENTINELS_SETUP
        .titled("Scaleguard Sentinels still gets its counter if the Dragon dies in response")
        .interaction(&[DRAGON, MURDER])
        .battlefield(P0, &[FOREST, FOREST, DRAGON])
        .hand(P0, &[SENTINELS])
        .battlefield(P1, &[SWAMP, SWAMP, SWAMP])
        .hand(P1, &[MURDER])
        .actions(&[
            ME.casts(SENTINELS),
            THEM.casts(MURDER),
            Resolve,
            ME.counters(SENTINELS, CounterKind::PlusOne, 1),
        ]),
    SENTINELS_SETUP
        .titled("Scaleguard Sentinels enters without a counter with neither reveal nor Dragon")
        .interaction(&[DRAGON])
        .battlefield(P1, &[DRAGON])
        .hand(P0, &[SENTINELS])
        .actions(&[
            ME.casts(SENTINELS),
            Resolve,
            ME.counters(SENTINELS, CounterKind::PlusOne, 0),
        ]),
    Scenario::new("Reanimated Scaleguard Sentinels enters without a counter even with a Dragon")
        .interaction(&[DRAGON, REANIMATE])
        .battlefield(P0, &[DRAGON, SWAMP])
        .hand(P0, &[REANIMATE])
        .graveyard(P0, &[SENTINELS])
        .actions(&[
            ME.casts(REANIMATE),
            Resolve,
            ME.controls(SENTINELS, 1),
            ME.counters(SENTINELS, CounterKind::PlusOne, 0),
        ]),
    SENTINELS_SETUP
        .titled("Scaleguard Sentinels's counter is present before enters triggers check its power")
        .interaction(&[DRAGON, BOND])
        .battlefield(P0, &[FOREST, FOREST, DRAGON, BOND])
        .hand(P0, &[SENTINELS])
        .library(P0, &[FOREST, FOREST])
        .actions(&[
            ME.casts(SENTINELS),
            Resolve,
            stack(1),
            Resolve,
            ME.counters(SENTINELS, CounterKind::PlusOne, 1),
            ME.has_cards(Zone::Hand, 1),
        ]),
    Scenario::new("Scaleguard Sentinels cast from the graveyard gets its +1/+1 counter")
        .interaction(&[DRAGON, LURRUS])
        .battlefield(P0, &[LURRUS, DRAGON, FOREST, FOREST])
        .graveyard(P0, &[SENTINELS])
        .actions(&[
            ME.casts(SENTINELS),
            Resolve,
            ME.counters(SENTINELS, CounterKind::PlusOne, 1),
        ]),
];

/// Cases where both `XMage` and Forge have bugs, tested in Vellum directly:
/// - A copy of a revealed Dragonlord's Prerogative still can't be countered ([CR 707.10]):
///   `XMage` checks `DragonOnTheBattlefieldWhileSpellWasCastWatcher` (which only watches
///   `SPELL_CAST`, never copies) for static abilities, and Forge requires `castFrom`/`castSA`
///   which copies lack.
/// - Orator of Ojutai's enters trigger still draws if Orator dies before it resolves ([CR 603.4]):
///   `XMage`'s watcher only records zone-change counters +0/+1, and Forge clears `castFrom`/`castSA`
///   when the creature moves to the graveyard.
#[cfg(test)]
mod both_oracles_bugged {
    use super::*;

    const COPIED_REVEALED_PREROGATIVE: Scenario = PREROGATIVE_SETUP
        .titled("A copy of a revealed Dragonlord's Prerogative still can't be countered")
        .interaction(&[DRAGON, FORK, WASH_AWAY])
        .battlefield(
            P0,
            &[
                ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, MOUNTAIN, MOUNTAIN, MOUNTAIN,
                MOUNTAIN, MOUNTAIN, MOUNTAIN,
            ],
        )
        .hand(P0, &[PREROGATIVE, DRAGON, FORK])
        .battlefield(P1, &[ISLAND])
        .hand(P1, &[WASH_AWAY])
        .library(
            P0,
            &[
                ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND,
            ],
        )
        .actions(&[
            reveals_for(PREROGATIVE),
            ME.casts(FORK),
            THEM.casts(WASH_AWAY),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.has_cards(Zone::Hand, 9),
        ]);

    const ORATOR_DIES_BEFORE_TRIGGER: Scenario = ORATOR_SETUP
        .titled("Orator of Ojutai still draws if Orator itself dies before its trigger resolves")
        .interaction(&[DRAGON, MURDER])
        .battlefield(P0, &[PLAINS, PLAINS, DRAGON])
        .hand(P0, &[ORATOR])
        .battlefield(P1, &[SWAMP, SWAMP, SWAMP])
        .hand(P1, &[MURDER])
        .actions(&[
            ME.casts(ORATOR),
            Resolve,
            stack(1),
            ME.passes(),
            THEM.casts(MURDER),
            THEM.targets(ORATOR),
            Resolve,
            ME.has_cards(Zone::Hand, 1),
        ]);

    #[test]
    fn copied_revealed_prerogative_cant_be_countered() {
        assert_eq!(
            crate::card_check::plays_alike_in_every_slot_order(
                PREROGATIVE,
                &COPIED_REVEALED_PREROGATIVE
            ),
            None
        );
    }

    #[test]
    fn orator_draws_after_dying_before_trigger_resolves() {
        assert_eq!(
            crate::card_check::plays_alike_in_every_slot_order(ORATOR, &ORATOR_DIES_BEFORE_TRIGGER),
            None
        );
    }
}
