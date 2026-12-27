// Generated from the card store by `just card header`: notes go below the end marker.
//! Master Biomancer {2}{G}{U}
//! Creature — Elf Wizard, 2/4
//!
//! Each other creature you control enters with a number of additional +1/+1 counters on it equal to
//! this creature's power and as a Mutant in addition to its other types.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MasterBiomancer
    .abilities(&[Ability::replacing(&Replacement::others_enter_as(
        &creature_you_control(),
        CounterKind::PlusOne,
        &Amount::Power(Objects::This),
        Subtype::Mutant,
    ))])
    .card();
