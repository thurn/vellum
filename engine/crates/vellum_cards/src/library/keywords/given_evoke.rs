//! Evoke that a permanent gives permanent spells cast from its controller's hand, and the copies
//! that the sacrifices make ([CR 702.74a], [CR 611.3d]).
//!
//! [CR 611.3d]: https://yawgatog.com/resources/magic-rules/#R6113d
//! [CR 702.74a]: https://yawgatog.com/resources/magic-rules/#R70274a

use vellum_card::{Castings, FaceIx, TurnStep, Zone};
use vellum_scenario::{Action, Assertion, P0, P1, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::names;

const ASHLING: &str = names::ASHLING_THE_LIMITLESS;
const FIRE: &str = names::FIRE_ELEMENTAL;
const EYES: &str = names::EYES_OF_THE_WISENT;
const IMPULSE: &str = names::ACT_ON_IMPULSE;
const GOBLIN: &str = names::RAGING_GOBLIN;
const MURDER: &str = names::MURDER;
const BOMBARDMENT: &str = names::GOBLIN_BOMBARDMENT;
const RAISE: &str = names::RAISE_DEAD;
const PLAINS: &str = names::PLAINS;
const ISLAND: &str = names::ISLAND;
const SWAMP: &str = names::SWAMP;
const MOUNTAIN: &str = names::MOUNTAIN;
const FOREST: &str = names::FOREST;

/// Player 0 casts `card` for the evoke cost a rule change gives.
const fn evokes(card: &'static str) -> Action {
    Action::Cast {
        player: P0,
        card,
        face: FaceIx::FRONT,
        costs: Castings::NONE.with_keyed(3),
    }
}

/// Whether player 0 may cast `card` from `zone` now, for any cost.
const fn castable(zone: Zone, card: &'static str, available: bool) -> Action {
    Action::assert(Assertion::CastAvailable {
        player: P0,
        zone,
        card,
        available,
    })
}

const SCENARIOS: &[Scenario] = &[
    // Fire Elemental's mana cost is {3}{R}{R}, which four lands can't pay.
    Scenario::new("an Elemental cast for the evoke it is given is sacrificed and copied")
        .interaction(&[FIRE])
        .battlefield(P0, &[ASHLING, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[FIRE])
        .actions(&[
            evokes(FIRE),
            Resolve,
            ME.controls(FIRE, 1),
            Resolve,
            ME.controls(FIRE, 0),
            ME.has(Zone::Graveyard, FIRE, 1),
            Resolve,
            ME.controls(FIRE, 1),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(FIRE),
            ME.done_attacking(),
            advance_to(1, TurnStep::End),
            THEM.life(15),
            Resolve,
            // The token is sacrificed, and a token makes no copy.
            ME.controls(FIRE, 0),
            stack(0),
        ]),
    Scenario::new("a kindred enchantment is given evoke too")
        .interaction(&[EYES])
        .battlefield(P0, &[ASHLING, FOREST, FOREST, FOREST, FOREST])
        .hand(P0, &[EYES])
        .actions(&[
            evokes(EYES),
            ME.tapped(FOREST, 4),
            Resolve,
            Resolve,
            ME.has(Zone::Graveyard, EYES, 1),
            Resolve,
            ME.controls(EYES, 1),
        ]),
    Scenario::new("an Elemental in exile is given no evoke")
        .interaction(&[FIRE, IMPULSE, GOBLIN])
        .battlefield(
            P0,
            &[
                ASHLING, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN,
            ],
        )
        .hand(P0, &[IMPULSE, FIRE])
        .library(P0, &[FIRE, GOBLIN, ISLAND, ISLAND])
        .actions(&[
            ME.casts(IMPULSE),
            Resolve,
            // Four lands are left, for the evoke cost and not for the mana cost.
            castable(Zone::Exile, GOBLIN, true),
            castable(Zone::Exile, FIRE, false),
            castable(Zone::Hand, FIRE, true),
        ]),
    Scenario::new("the spell keeps its evoke after the permanent that gave it has left")
        .interaction(&[FIRE, MURDER])
        .battlefield(P0, &[ASHLING, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .battlefield(P1, &[SWAMP, SWAMP, SWAMP])
        .hand(P0, &[FIRE])
        .hand(P1, &[MURDER])
        .actions(&[
            evokes(FIRE),
            THEM.casts(MURDER),
            // Neither player can respond to Murder, so it has resolved.
            ME.controls(ASHLING, 0),
            stack(1),
            Resolve,
            ME.controls(FIRE, 1),
            Resolve,
            ME.controls(FIRE, 0),
            ME.has(Zone::Graveyard, FIRE, 1),
            stack(0),
        ]),
    Scenario::new("one payment saves one of two copies of an Elemental sacrificed twice")
        .interaction(&[FIRE, RAISE])
        .battlefield(
            P0,
            &[
                ASHLING, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN,
                MOUNTAIN, MOUNTAIN, SWAMP, PLAINS, ISLAND, SWAMP, FOREST,
            ],
        )
        .hand(P0, &[FIRE, RAISE])
        .actions(&[
            evokes(FIRE),
            Resolve,
            Resolve,
            Resolve,
            ME.casts(RAISE),
            Resolve,
            evokes(FIRE),
            Resolve,
            ME.controls(FIRE, 2),
            Resolve,
            ME.has(Zone::Graveyard, FIRE, 1),
            Resolve,
            ME.controls(FIRE, 2),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(1, TurnStep::End),
            Resolve,
            ME.yes(),
            ME.controls(FIRE, 2),
            Resolve,
            ME.controls(FIRE, 1),
            stack(0),
        ]),
    Scenario::new("its own sacrifice copies the permanent that watches for it")
        .interaction(&[BOMBARDMENT])
        .battlefield(P0, &[ASHLING, BOMBARDMENT])
        .actions(&[
            ME.activates(BOMBARDMENT, 0),
            ME.targets_player(THEM),
            ME.has(Zone::Graveyard, ASHLING, 1),
            Resolve,
            ME.controls(ASHLING, 1),
        ]),
];

/// This module's scenarios by the card that has the ability.
pub(super) static BY_CARD: &[(&str, &[Scenario])] = &[(ASHLING, SCENARIOS)];
