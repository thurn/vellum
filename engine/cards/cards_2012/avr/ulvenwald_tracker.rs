// Generated from the card store by `just card header`: notes go below the end marker.
//! Ulvenwald Tracker {G}
//! Creature — Human Shaman, 1/1
//!
//! {1}{G}, {T}: Target creature you control fights another target creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UlvenwaldTracker
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}{G}"), &[CostPart::TAP]))
            .targeting(&[
                TargetSpec::permanent(creature_you_control()),
                TargetSpec::creature().distinct(),
            ])
            .effect(&fight(target(), nth_target(1))),
    ])
    .card();
