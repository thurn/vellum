// Generated from the card store by `just card header`: notes go below the end marker.
//! Shinewend {1}{W}
//! Creature — Elemental, 0/0
//!
//! Flying
//! This creature enters with a +1/+1 counter on it.
//! {1}{W}, Remove a +1/+1 counter from this creature: Destroy target enchantment.
// End of the generated card header.
// Provisional (unread 5b8b890c01b5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Shinewend
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Fixed(1),
        )),
        Ability::activated(Cost::of(
            mana("{1}{W}"),
            &[CostPart::remove(CounterKind::PlusOne)],
        ))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::ENCHANTMENT),
        ))
        .effect(&destroy(target())),
    ])
    .card();
