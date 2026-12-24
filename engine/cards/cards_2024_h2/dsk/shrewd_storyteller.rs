// Generated from the card store by `just card header`: notes go below the end marker.
//! Shrewd Storyteller {1}{G}{W}
//! Creature — Human Survivor, 3/3
//!
//! Survival — At the beginning of your second main phase, if this creature is tapped, put a +1/+1
//! counter on target creature.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShrewdStoryteller
    .abilities(&[
        Ability::triggered(&Trigger::first_step(TurnStep::PostcombatMain, Players::You))
            .only_if(&Condition::Is(this(), Filter::Tapped))
            .target(&TargetSpec::creature())
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
    ])
    .flavor_words(&[FlavorWord::new(0, "Survival")])
    .card();
