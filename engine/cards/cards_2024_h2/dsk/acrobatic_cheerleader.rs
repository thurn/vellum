// Generated from the card store by `just card header`: notes go below the end marker.
//! Acrobatic Cheerleader {1}{W}
//! Creature — Human Survivor, 2/2
//!
//! Survival — At the beginning of your second main phase, if this creature is tapped, put a flying
//! counter on it. This ability triggers only once.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AcrobaticCheerleader
    .abilities(&[
        Ability::triggered(&Trigger::first_step(TurnStep::PostcombatMain, Players::You))
            .only_if(&Condition::Is(this(), Filter::Tapped))
            .triggers_only_once()
            .effect(&add_counters(this(), CounterKind::Flying, 1)),
    ])
    .flavor_words(&[FlavorWord::new(0, "Survival")])
    .card();
