// Generated from the card store by `just card header`: notes go below the end marker.
//! Miracle Worker {W}
//! Creature — Human Cleric, 1/1
//!
//! {T}: Destroy target Aura attached to a creature you control.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const HOSTS: Objects = permanents(creature_you_control());

pub static CARD: CardDef = Printed::MiracleWorker
    .abilities(&[
        Ability::activated(Cost::of(ManaCost::NONE, &[CostPart::TAP]))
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
