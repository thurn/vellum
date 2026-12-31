// Generated from the card store by `just card header`: notes go below the end marker.
//! Savaen Elves {G}
//! Creature — Elf, 1/1
//!
//! {G}{G}, {T}: Destroy target Aura attached to a land.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const HOSTS: Objects = permanents(land());

pub static CARD: CardDef = Printed::SavaenElves
    .abilities(&[
        Ability::activated(Cost::of(mana("{G}{G}"), &[CostPart::TAP]))
            .target(&TargetSpec::permanent(Filter::All(&[
                Filter::Subtype(Subtype::Aura),
                Filter::AttachedTo(&HOSTS),
            ])))
            .effect(&destroy(target())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
