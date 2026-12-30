// Generated from the card store by `just card header`: notes go below the end marker.
//! Barrow Ghoul {1}{B}
//! Creature — Zombie, 4/4
//!
//! At the beginning of your upkeep, sacrifice this creature unless you exile the top creature card
//! of your graveyard.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BarrowGhoul
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&unless(
            &sacrifice(this()),
            you(),
            Cost::part(&CostPart::exile_top_of_graveyard(Filter::Types(
                Types::CREATURE,
            ))),
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const GHOUL: &str = Card::BarrowGhoul;
    const CREATURE: &str = Prop::Vanilla;
    const OTHER: &str = Prop::Flier;
    const ISLAND: &str = Card::Island;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("the creature card nearest the top is exiled, past a land")
            .at(2, P1, TurnStep::End)
            .battlefield(P0, &[GHOUL])
            .graveyard(P0, &[ISLAND, CREATURE, OTHER])
            .actions(&[
                advance_to(3, TurnStep::Upkeep),
                Resolve,
                ME.yes(),
                ME.controls(GHOUL, 1),
                ME.has(Zone::Exile, CREATURE, 1),
                ME.has(Zone::Graveyard, OTHER, 1),
                ME.has(Zone::Graveyard, ISLAND, 1),
            ]),
        Scenario::new("declining sacrifices it and keeps the creature card")
            .at(2, P1, TurnStep::End)
            .battlefield(P0, &[GHOUL])
            .graveyard(P0, &[CREATURE])
            .actions(&[
                advance_to(3, TurnStep::Upkeep),
                Resolve,
                ME.no(),
                ME.has(Zone::Graveyard, GHOUL, 1),
                ME.has(Zone::Graveyard, CREATURE, 1),
            ]),
        Scenario::new("another player's creature card does not keep it")
            .at(2, P1, TurnStep::End)
            .battlefield(P0, &[GHOUL])
            .graveyard(P0, &[ISLAND])
            .graveyard(P1, &[CREATURE])
            .actions(&[
                advance_to(3, TurnStep::Upkeep),
                Resolve,
                ME.has(Zone::Graveyard, GHOUL, 1),
                THEM.has(Zone::Graveyard, CREATURE, 1),
            ]),
    ];
}
