// Generated from the card store by `just card header`: notes go below the end marker.
//! Steelbane Hydra {X}{G}{G}
//! Creature — Turtle Hydra, 0/0
//!
//! This creature enters with X +1/+1 counters on it.
//! {2}{G}, Remove a +1/+1 counter from this creature: Destroy target artifact or enchantment.
// End of the generated card header.
// Phase draft be58a2c8db6a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SteelbaneHydra
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::X,
        )),
        Ability::activated(Cost::of(
            mana("{2}{G}"),
            &[CostPart::remove(CounterKind::PlusOne)],
        ))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::ENCHANTMENT),
            ]),
        ))
        .effect(&destroy(target())),
    ])
    .card();
