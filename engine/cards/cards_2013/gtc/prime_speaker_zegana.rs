// Generated from the card store by `just card header`: notes go below the end marker.
//! Prime Speaker Zegana {2}{G}{G}{U}{U}
//! Legendary Creature — Merfolk Wizard, 1/1
//!
//! Prime Speaker Zegana enters with X +1/+1 counters on it, where X is the greatest power among
//! other creatures you control.
//! When Prime Speaker Zegana enters, draw cards equal to its power.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PrimeSpeakerZegana
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Greatest(
                Stat::Power,
                &Objects::Other(&permanents(creature_you_control())),
            ),
        )),
        when_enters(&Effect::Draw {
            player: you(),
            count: Amount::Power(Objects::This),
        }),
    ])
    .card();
