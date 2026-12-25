// Generated from the card store by `just card header`: notes go below the end marker.
//! Idyllic Grange
//! Land — Plains
//!
//! ({T}: Add {W}.)
//! This land enters tapped unless you control three or more other Plains.
//! When this land enters untapped, put a +1/+1 counter on target creature you control.
// End of the generated card header.
// Provisional (unread 00a5c3525916, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IdyllicGrange
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::White)),
        Ability::replacing(&Replacement::enters_tapped_unless_you_control(
            3,
            &Filter::Subtype(Subtype::Plains),
        )),
        Ability::triggered(&Trigger::ENTERS_UNTAPPED)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
    ])
    .card();
