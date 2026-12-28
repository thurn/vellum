// Generated from the card store by `just card header`: notes go below the end marker.
//! Loxodon Peacekeeper {1}{W}
//! Creature — Elephant Soldier, 4/4
//!
//! At the beginning of your upkeep, the player with the lowest life total gains control of this
//! creature. If two or more players are tied for lowest life total, you choose one of them, and
//! that player gains control of this creature.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LoxodonPeacekeeper
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            choose_player_among(you(), &Filter::Whose(&Players::LeastLife)),
            modify(
                this(),
                &[Modification::ControlBy(&Players::Chosen)],
                Duration::Indefinite,
            ),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const PEACEKEEPER: &str = Card::LoxodonPeacekeeper;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("the player with the lowest life total gains control of it")
            .at(2, P1, TurnStep::PostcombatMain)
            .battlefield(P0, &[PEACEKEEPER])
            .life(P1, 12)
            .actions(&[
                advance_to(3, TurnStep::Upkeep),
                Resolve,
                THEM.controls(PEACEKEEPER, 1),
            ]),
        Scenario::new("of tied players its controller chooses who gains control of it")
            .at(2, P1, TurnStep::PostcombatMain)
            .battlefield(P0, &[PEACEKEEPER])
            .actions(&[
                advance_to(3, TurnStep::Upkeep),
                Resolve,
                ME.chooses_player(THEM),
                THEM.controls(PEACEKEEPER, 1),
            ]),
    ];
}
