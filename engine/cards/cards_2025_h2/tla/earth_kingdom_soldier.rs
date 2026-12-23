// Generated from the card store by `just card header`: notes go below the end marker.
//! Earth Kingdom Soldier {4}{G/W}
//! Creature — Human Soldier, 3/4
//!
//! Vigilance
//! When this creature enters, put a +1/+1 counter on each of up to two target creatures you
//! control.
// End of the generated card header.
// Provisional (sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EarthKingdomSoldier
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        when_enters(&add_counters(target(), CounterKind::PlusOne, 1)).target(&TargetSpec::up_to(
            2,
            TargetKind::Permanent,
            Filter::All(&[creature(), yours()]),
        )),
    ])
    .card();
