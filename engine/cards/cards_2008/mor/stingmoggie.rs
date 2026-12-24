// Generated from the card store by `just card header`: notes go below the end marker.
//! Stingmoggie {3}{R}
//! Creature — Elemental, 0/0
//!
//! This creature enters with two +1/+1 counters on it.
//! {3}{R}, Remove a +1/+1 counter from this creature: Destroy target artifact or land.
// End of the generated card header.
// Provisional (unread e7dde9bc388d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Stingmoggie
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Fixed(2),
        )),
        Ability::activated(Cost::of(
            mana("{3}{R}"),
            &[CostPart::remove(CounterKind::PlusOne)],
        ))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[Filter::Types(Types::ARTIFACT), Filter::Types(Types::LAND)]),
        ))
        .effect(&destroy(target())),
    ])
    .card();
