// Generated from the card store by `just card header`: notes go below the end marker.
//! Vastwood Fortification {G}
//! Instant
//!
//! Put a +1/+1 counter on target creature.
//!
//! Vastwood Thicket
//! Land
//!
//! This land enters tapped.
//! {T}: Add {G}.
// End of the generated card header.
// Phase draft f0d0916334d0: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::VastwoodFortification,
    PrintedShape::VastwoodFortification,
    &[
        Printed::VastwoodFortification.abilities(&[Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&add_counters(target(), CounterKind::PlusOne, 1))]),
        Printed::VastwoodThicket.abilities(&[
            Ability::replacing(&Replacement::ENTERS_TAPPED),
            Ability::tap_for_mana(ManaSet::one(ManaColor::Green)),
        ]),
    ],
);
