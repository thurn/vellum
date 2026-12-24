// Generated from the card store by `just card header`: notes go below the end marker.
//! Midnight Mangler {1}{U}
//! Artifact — Vehicle, 3/3
//!
//! During turns other than yours, this Vehicle is an artifact creature.
//! Crew 2 (Tap any number of creatures you control with total power 2 or more: This Vehicle becomes
//! an artifact creature until end of turn.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MidnightMangler
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: Some(Condition::Not(&Condition::TurnOf(Players::You))),
            modifications: &[Modification::AddTypes(
                Types::ARTIFACT.union(Types::CREATURE),
            )],
        }),
        Ability::crew(2),
    ])
    .card();
