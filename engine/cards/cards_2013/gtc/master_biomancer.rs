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

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const MIMIC: &str = Card::MetallicMimic;
    const BIOMANCER: &str = Card::MasterBiomancer;
    const BEARS: &str = Card::GrizzlyBears;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Metallic Mimic counts the Mutant type Master Biomancer gives Grizzly Bears",
    )
    .interaction(&[MIMIC])
    .battlefield(
        P0,
        &[
            Card::Forest,
            Card::Forest,
            Card::Forest,
            Card::Forest,
            Card::Forest,
            Card::Forest,
            Card::Forest,
            Card::Island,
        ],
    )
    .hand(P0, &[MIMIC, BIOMANCER, BEARS])
    .actions(&[
        ME.casts(MIMIC),
        Resolve,
        ME.chooses_named("Mutant"),
        ME.casts(BIOMANCER),
        Resolve,
        ME.counters(BIOMANCER, CounterKind::PlusOne, 0),
        ME.casts(BEARS),
        Resolve,
        ME.has_subtype(BEARS, Subtype::Bear, true),
        ME.has_subtype(BEARS, Subtype::Mutant, true),
        ME.counters(BEARS, CounterKind::PlusOne, 3),
    ])];
}
