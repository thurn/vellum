// Generated from the card store by `just card header`: notes go below the end marker.
//! Ornery Tumblewagg {2}{G}
//! Creature — Brushwagg Mount, 2/2
//!
//! At the beginning of combat on your turn, put a +1/+1 counter on target creature.
//! Whenever this creature attacks while saddled, double the number of +1/+1 counters on target
//! creature.
//! Saddle 2 (Tap any number of other creatures you control with total power 2 or more: This Mount
//! becomes saddled until end of turn. Saddle only as a sorcery.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OrneryTumblewagg
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .target(&TargetSpec::creature())
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
        Ability::triggered(&Trigger::ATTACKS)
            .triggers_while(&Condition::Is(Objects::This, Filter::Saddled))
            .target(&TargetSpec::creature())
            .effect(&double_counters(target(), CounterKind::PlusOne)),
        Ability::saddle(2),
    ])
    .card();
