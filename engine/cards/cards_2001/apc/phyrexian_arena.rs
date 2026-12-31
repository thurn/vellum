// Generated from the card store by `just card header`: notes go below the end marker.
//! Phyrexian Arena {1}{B}{B}
//! Enchantment
//!
//! At the beginning of your upkeep, you draw a card and lose 1 life.
// End of the generated card header.
// Provisional (unread bfb7082daaf4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PhyrexianArena
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&sequence(&[draw(you(), 1), lose_life(you(), 1)])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ARENA: &str = Card::PhyrexianArena;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("a setup at the untap step triggers in that turn's upkeep")
                .at(3, P0, TurnStep::Untap)
                .battlefield(P0, &[ARENA])
                .library(P0, &[Card::Island; 4])
                .library(P1, &[Card::Island; 4])
                .actions(&[
                    advance_to(3, TurnStep::Upkeep),
                    Resolve,
                    ME.life(19),
                    advance_to(3, TurnStep::PrecombatMain),
                ]),
        ];
}
