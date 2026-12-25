// Generated from the card store by `just card header`: notes go below the end marker.
//! Basri's Acolyte {2}{W}{W}
//! Creature — Cat Cleric, 2/3
//!
//! Lifelink (Damage dealt by this creature also causes you to gain that much life.)
//! When this creature enters, put a +1/+1 counter on each of up to two other target creatures you
//! control.
// End of the generated card header.
// Provisional (unread df8a95949bf8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BasrisAcolyte
    .keywords(Keywords::LIFELINK)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(
            &TargetSpec::up_to(
                2,
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            )
            .other(),
        )
        .effect(&add_counters(target(), CounterKind::PlusOne, 1))])
    .card();
