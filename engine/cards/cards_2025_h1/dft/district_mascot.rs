// Generated from the card store by `just card header`: notes go below the end marker.
//! District Mascot {G}
//! Creature — Dog Mount, 0/0
//!
//! This creature enters with a +1/+1 counter on it.
//! {1}{G}, Remove two +1/+1 counters from this creature: Destroy target artifact.
//! Whenever this creature attacks while saddled, put a +1/+1 counter on it.
//! Saddle 1
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DistrictMascot
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Fixed(1),
        )),
        Ability::activated(Cost::of(
            mana("{1}{G}"),
            &[CostPart::remove_n(CounterKind::PlusOne, 2)],
        ))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::ARTIFACT),
        ))
        .effect(&destroy(target())),
        Ability::triggered(&Trigger::ATTACKS)
            .triggers_while(&Condition::Is(Objects::This, Filter::Saddled))
            .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
        Ability::saddle(1),
    ])
    .card();
