// Generated from the card store by `just card header`: notes go below the end marker.
//! Granite Grip {2}{R}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +1/+0 for each Mountain you control.
// End of the generated card header.
// Provisional (unread 467fd1b9815c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GraniteGrip
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::pt_by(
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Mountain),
                    Filter::Whose(&Players::You),
                ]))),
                &Amount::Fixed(0),
                PtSigns::Plus,
            )],
        }),
    ])
    .card();
