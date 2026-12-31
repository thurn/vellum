// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Test Pilot {1}{U}{R}
//! Creature — Goblin Pilot Wizard, 0/2
//!
//! Flying
//! {T}: This creature deals 2 damage to any target chosen at random.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoblinTestPilot
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::any_target().at_random())
        .effect(&deal_damage_to_any_target(2))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const PILOT: &str = Card::GoblinTestPilot;

    const MASK: &str = Card::IvoryMask;

    const KOPALA: &str = Card::KopalaWardenOfWaves;
    const TRIDENT: &str = Card::MerfolkOfThePearlTrident;

    pub const SCENARIOS: &[Scenario] = &[
        // With both players given shroud, the Pilot is the one thing it can target.
        Scenario::new("Goblin Test Pilot with one possible target hits it")
            .interaction(&[MASK])
            .battlefield(P0, &[PILOT, MASK])
            .battlefield(P1, &[MASK])
            .actions(&[
                ME.activates(PILOT, 0),
                Resolve,
                ME.has(Zone::Graveyard, PILOT, 1),
                ME.life(20),
                THEM.life(20),
            ]),
        // The players come first, by seat, then the permanents, and a die roll says which.
        Scenario::new("Goblin Test Pilot's target drawn at random can be the opponent")
            .rolls(&[2])
            .battlefield(P0, &[PILOT])
            .actions(&[ME.activates(PILOT, 0), Resolve, THEM.life(18), ME.life(20)]),
        Scenario::new("Goblin Test Pilot's target drawn at random can be its controller")
            .rolls(&[1])
            .battlefield(P0, &[PILOT])
            .actions(&[ME.activates(PILOT, 0), Resolve, THEM.life(20), ME.life(18)]),
        Scenario::new("Goblin Test Pilot's target drawn at random can be itself")
            .rolls(&[3])
            .battlefield(P0, &[PILOT])
            .actions(&[
                ME.activates(PILOT, 0),
                Resolve,
                ME.has(Zone::Graveyard, PILOT, 1),
            ]),
        // Kopala's controller's Merfolk are in the draw, after the players and the Pilot, whether or
        // not the {2} more that each costs to target can be paid.
        Scenario::new("Goblin Test Pilot's controller pays {2} for a Merfolk drawn at random")
            .interaction(&[KOPALA, TRIDENT])
            .rolls(&[5])
            .battlefield(P0, &[PILOT, Card::Island, Card::Island])
            .battlefield(P1, &[KOPALA, TRIDENT])
            .actions(&[
                ME.activates(PILOT, 0),
                ME.tapped(Card::Island, 2),
                Resolve,
                THEM.has(Zone::Graveyard, TRIDENT, 1),
            ]),
        // The activation is undone (CR 734.1), and may be begun again.
        Scenario::new(
            "Goblin Test Pilot's activation is undone if what is drawn can't be paid for",
        )
        .interaction(&[KOPALA, TRIDENT])
        .rolls(&[5, 4, 2])
        .battlefield(P0, &[PILOT, Card::Island])
        .battlefield(P1, &[KOPALA, TRIDENT])
        .actions(&[
            ME.activates(PILOT, 0),
            stack(0),
            ME.tapped(PILOT, 0),
            ME.activates(PILOT, 0),
            stack(0),
            ME.tapped(PILOT, 0),
            ME.activates(PILOT, 0),
            stack(1),
            ME.tapped(PILOT, 1),
            ME.tapped(Card::Island, 0),
            Resolve,
            THEM.life(18),
        ]),
    ];
}
