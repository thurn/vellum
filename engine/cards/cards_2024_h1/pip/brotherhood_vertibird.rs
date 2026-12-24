// Generated from the card store by `just card header`: notes go below the end marker.
//! Brotherhood Vertibird {3}
//! Artifact — Vehicle, */4
//!
//! Flying
//! Brotherhood Vertibird's power is equal to the number of artifacts you control.
//! Crew 2 (Tap any number of creatures you control with total power 2 or greater: This Vehicle
//! becomes an artifact creature until end of turn.)
// End of the generated card header.
// Provisional (unread a3fa758d97a5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BrotherhoodVertibird
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[power_is(&Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Whose(&Players::You),
            ]))))],
        }),
        Ability::crew(2),
    ])
    .card();
