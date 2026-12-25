//! A mana ability that costs life and that a continuous effect grants: "Other Caves you control
//! have "{T}, Pay 1 life: Add one mana of any color."" The land with the ability taps, and its
//! controller pays the life ([CR 119.4]): "the player may do so only if their life total is greater
//! than or equal to the amount of the payment."
//!
//! [CR 119.4]: https://yawgatog.com/resources/magic-rules/#R1194

use vellum_engine::{DecisionKind, TurnStep};
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM};

use crate::names;

pub const MONUMENT: &str = names::FORGOTTEN_MONUMENT;

/// A Cave with "{T}: Add {C}." and an ability that sacrifices it for a land, not for mana.
const VEIN: &str = names::PROMISING_VEIN;
/// {R}
const GOBLIN: &str = names::RAGING_GOBLIN;
/// {1}{R}
const PIKER: &str = names::GOBLIN_PIKER;
/// {1}
const SCIMITAR: &str = names::LEONIN_SCIMITAR;

pub const FROM_CAVES: &[Scenario] = &[
    Scenario::new("Another Cave taps and takes 1 life for the red mana it is granted")
        .interaction(&[VEIN])
        .battlefield(P0, &[MONUMENT, VEIN])
        .hand(P0, &[GOBLIN])
        .actions(&[
            ME.casts(GOBLIN),
            ME.tapped(VEIN, 1),
            ME.tapped(MONUMENT, 0),
            ME.life(19),
            Resolve,
            ME.controls(GOBLIN, 1),
        ]),
    Scenario::new("Two Caves pay for {1}{R} with 1 life")
        .interaction(&[VEIN])
        .battlefield(P0, &[MONUMENT, VEIN])
        .hand(P0, &[PIKER])
        .actions(&[ME.casts(PIKER), ME.life(19), Resolve, ME.controls(PIKER, 1)]),
    Scenario::new("A Cave's own colorless mana pays for {1} with no life")
        .interaction(&[VEIN])
        .battlefield(P0, &[MONUMENT, VEIN])
        .hand(P0, &[SCIMITAR])
        .actions(&[
            ME.casts(SCIMITAR),
            ME.life(20),
            Resolve,
            ME.controls(SCIMITAR, 1),
        ]),
    Scenario::new("Each of two Forgotten Monuments has the ability the other grants")
        .battlefield(P0, &[MONUMENT, MONUMENT])
        .hand(P0, &[GOBLIN])
        .actions(&[
            ME.casts(GOBLIN),
            ME.tapped(MONUMENT, 1),
            ME.life(19),
            Resolve,
            ME.controls(GOBLIN, 1),
        ]),
    Scenario::new("A Forgotten Monument alone doesn't have the ability it grants")
        .battlefield(P0, &[MONUMENT])
        .hand(P0, &[GOBLIN, SCIMITAR])
        // Passing and the Scimitar: its colorless mana can't pay for the Goblin.
        .actions(&[ME.deciding(DecisionKind::Priority, 2)]),
    Scenario::new("An opponent's Cave has only its own ability")
        .interaction(&[VEIN])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[MONUMENT])
        .battlefield(P1, &[VEIN])
        .hand(P1, &[GOBLIN, SCIMITAR])
        .actions(&[THEM.deciding(DecisionKind::Priority, 2)]),
];
