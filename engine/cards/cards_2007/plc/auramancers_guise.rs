// Generated from the card store by `just card header`: notes go below the end marker.
//! Auramancer's Guise {2}{U}{U}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +2/+2 for each Aura attached to it and has vigilance.
// End of the generated card header.
// Provisional (unread cc981c1752c0, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AuramancersGuise
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::pt_by(
                    &Amount::Times(
                        2,
                        &Amount::Count(&permanents(Filter::All(&[
                            Filter::Subtype(Subtype::Aura),
                            Filter::AttachedTo(&Objects::AttachedTo),
                        ]))),
                    ),
                    &Amount::Times(
                        2,
                        &Amount::Count(&permanents(Filter::All(&[
                            Filter::Subtype(Subtype::Aura),
                            Filter::AttachedTo(&Objects::AttachedTo),
                        ]))),
                    ),
                    PtSigns::Plus,
                ),
                Modification::AddKeywords(Keywords::VIGILANCE),
            ],
        }),
    ])
    .card();
