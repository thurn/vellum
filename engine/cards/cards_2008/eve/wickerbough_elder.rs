// Generated from the card store by `just card header`: notes go below the end marker.
//! Wickerbough Elder {3}{G}
//! Creature — Treefolk Shaman, 4/4
//!
//! This creature enters with a -1/-1 counter on it.
//! {G}, Remove a -1/-1 counter from this creature: Destroy target artifact or enchantment.
// End of the generated card header.
// Provisional (unread dd793d12057f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WickerboughElder
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::MinusOne,
            &Amount::Fixed(1),
        )),
        Ability::activated(Cost::of(
            mana("{G}"),
            &[CostPart::remove(CounterKind::MinusOne)],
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
