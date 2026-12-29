//! Cascade that a permanent gives only the spells its controller casts from their hand
//! ([`vellum_card::Filter::CastFromOwnersHand`]), as Wildsear, Scouring Maw does.

use vellum_engine::{DecisionKind, Zone};
use vellum_scenario::{P0, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, stack};

use crate::names;

pub(super) const WILDSEAR: &str = names::WILDSEAR_SCOURING_MAW;
/// {1}{R}, an enchantment, so its cascade finds a spell with mana value 1.
const BOMBARDMENT: &str = names::GOBLIN_BOMBARDMENT;
/// {R}, an enchantment, which would cascade too if it were cast from a hand.
const SEAL: &str = names::SEAL_OF_FIRE;
const BOLT: &str = names::LIGHTNING_BOLT;
const FOREST: &str = names::FOREST;
const MOUNTAIN: &str = names::MOUNTAIN;
const PLAINS: &str = names::PLAINS;

pub(super) const SCENARIOS: &[Scenario] = &[
    // Cascade casts its card from exile, so that enchantment spell has no cascade.
    Scenario::new("An enchantment spell cast from hand cascades, and the one it casts does not")
        .interaction(&[BOMBARDMENT, SEAL])
        .battlefield(P0, &[WILDSEAR, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[BOMBARDMENT])
        .library(P0, &[PLAINS, SEAL, FOREST])
        .actions(&[
            ME.casts(BOMBARDMENT),
            stack(2),
            Resolve,
            ME.has(Zone::Exile, SEAL, 1),
            ME.chooses(DecisionKind::CastOffer, SEAL),
            stack(2),
            Resolve,
            ME.controls(SEAL, 1),
            Resolve,
            ME.controls(BOMBARDMENT, 1),
        ]),
    Scenario::new("A spell cast from hand that is no enchantment has no cascade")
        .interaction(&[BOLT])
        .battlefield(P0, &[WILDSEAR, MOUNTAIN])
        .hand(P0, &[BOLT])
        .library(P0, &[PLAINS, FOREST])
        .actions(&[
            ME.casts(BOLT),
            ME.targets_player(THEM),
            stack(1),
            Resolve,
            THEM.life(17),
        ]),
];
