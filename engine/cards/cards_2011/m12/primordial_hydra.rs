// Generated from the card store by `just card header`: notes go below the end marker.
//! Primordial Hydra {X}{G}{G}
//! Creature — Hydra, 0/0
//!
//! This creature enters with X +1/+1 counters on it.
//! At the beginning of your upkeep, double the number of +1/+1 counters on this creature.
//! This creature has trample as long as it has ten or more +1/+1 counters on it.
// End of the generated card header.
// Provisional (unread bc7afdac286c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PrimordialHydra
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::X,
        )),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&double_counters(this(), CounterKind::PlusOne)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Counters(Objects::This, CounterKind::PlusOne),
                Comparison::AtLeast,
                Amount::Fixed(10),
            )),
            modifications: &[Modification::AddKeywords(Keywords::TRAMPLE)],
        }),
    ])
    .card();
