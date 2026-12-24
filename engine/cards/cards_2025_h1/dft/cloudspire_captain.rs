// Generated from the card store by `just card header`: notes go below the end marker.
//! Cloudspire Captain {2}{W}
//! Creature — Human Pilot, 2/3
//!
//! Mounts and Vehicles you control get +1/+1.
//! This creature saddles Mounts and crews Vehicles as though its power were 2 greater.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
pub static CARD: CardDef = Printed::CloudspireCaptain
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::AnyOf(&[
                    Filter::Subtype(Subtype::Mount),
                    Filter::Subtype(Subtype::Vehicle),
                ]),
                yours(),
            ])),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::rule_change(&crews_with(Objects::This, CrewPower::Plus(2))),
    ])
    .card();
