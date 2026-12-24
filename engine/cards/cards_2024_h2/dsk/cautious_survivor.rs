// Generated from the card store by `just card header`: notes go below the end marker.
//! Cautious Survivor {3}{G}
//! Creature — Elf Survivor, 4/4
//!
//! Survival — At the beginning of your second main phase, if this creature is tapped, you gain 2
//! life.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CautiousSurvivor
    .abilities(&[
        Ability::triggered(&Trigger::first_step(TurnStep::PostcombatMain, Players::You))
            .only_if(&Condition::Is(this(), Filter::Tapped))
            .effect(&gain_life(you(), 2)),
    ])
    .flavor_words(&[FlavorWord::new(0, "Survival")])
    .card();
