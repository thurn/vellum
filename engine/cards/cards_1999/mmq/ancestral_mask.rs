// Generated from the card store by `just card header`: notes go below the end marker.
//! Ancestral Mask {2}{G}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +2/+2 for each other enchantment on the battlefield.
// End of the generated card header.
// Provisional (unread 564b5f7b7c7d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AncestralMask
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::pt_by(
                &Amount::Times(
                    2,
                    &Amount::Count(&Objects::Other(&permanents(Filter::All(&[
                        Filter::Types(Types::ENCHANTMENT),
                        Filter::InZone(Zone::Battlefield),
                    ])))),
                ),
                &Amount::Times(
                    2,
                    &Amount::Count(&Objects::Other(&permanents(Filter::All(&[
                        Filter::Types(Types::ENCHANTMENT),
                        Filter::InZone(Zone::Battlefield),
                    ])))),
                ),
                PtSigns::Plus,
            )],
        }),
    ])
    .card();
