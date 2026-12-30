// Generated from the card store by `just card header`: notes go below the end marker.
//! Kjeldoran Gargoyle {5}{W}
//! Creature — Gargoyle, 3/3
//!
//! Flying, first strike
//! Whenever this creature deals damage, you gain that much life.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KjeldoranGargoyle
    .keywords(Keywords::FIRST_STRIKE.union(Keywords::FLYING))
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_DAMAGE).effect(&Effect::GainLife {
            player: you(),
            amount: Amount::Carried,
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[Scenario::new("damage from another creature gains no life")
            .battlefield(P0, &[Card::KjeldoranGargoyle, Card::HillGiant])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Card::HillGiant),
                ME.done_attacking(),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(17),
                ME.life(20),
            ])];
}
