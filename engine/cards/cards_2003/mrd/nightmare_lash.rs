// Generated from the card store by `just card header`: notes go below the end marker.
//! Nightmare Lash {4}
//! Artifact — Equipment
//!
//! Equipped creature gets +1/+1 for each Swamp you control.
//! Equip—Pay 3 life. (Pay 3 life: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (unread d319f64a0128, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NightmareLash
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::pt_by(
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Swamp),
                    Filter::Whose(&Players::You),
                ]))),
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Swamp),
                    Filter::Whose(&Players::You),
                ]))),
                PtSigns::Plus,
            )],
        }),
        Ability::activated(Cost::of_parts(&[CostPart::Life(3)]))
            .as_a_sorcery()
            .target(&TargetSpec::permanent(creature_you_control()))
            .effect(&attach(this(), target())),
    ])
    .card();
