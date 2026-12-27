// Generated from the card store by `just card header`: notes go below the end marker.
//! Dauntless Dourbark {3}{G}
//! Creature — Treefolk Warrior, */*
//!
//! Dauntless Dourbark's power and toughness are each equal to the number of Forests you control
//! plus the number of Treefolk you control.
//! This creature has trample as long as you control another Treefolk.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DauntlessDourbark
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[pt_are(
                &Amount::Sum(
                    &Amount::Count(&permanents(Filter::All(&[
                        Filter::Subtype(Subtype::Forest),
                        Filter::Whose(&Players::You),
                    ]))),
                    &Amount::Count(&permanents(Filter::All(&[
                        Filter::Subtype(Subtype::Treefolk),
                        Filter::Whose(&Players::You),
                    ]))),
                ),
                &Amount::Sum(
                    &Amount::Count(&permanents(Filter::All(&[
                        Filter::Subtype(Subtype::Forest),
                        Filter::Whose(&Players::You),
                    ]))),
                    &Amount::Count(&permanents(Filter::All(&[
                        Filter::Subtype(Subtype::Treefolk),
                        Filter::Whose(&Players::You),
                    ]))),
                ),
            )],
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Count(&Objects::Other(&Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::All(&[
                        Filter::Subtype(Subtype::Treefolk),
                        Filter::Whose(&Players::You),
                    ]),
                })),
                Comparison::AtLeast,
                Amount::Fixed(1),
            )),
            modifications: &[Modification::AddKeywords(Keywords::TRAMPLE)],
        }),
    ])
    .card();
