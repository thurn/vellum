// Generated from the card store by `just card header`: notes go below the end marker.
//! Bearded Axe {2}{R}
//! Artifact — Equipment
//!
//! Equipped creature gets +1/+1 for each Dwarf, Equipment, and/or Vehicle you control.
//! Equip {2}
// End of the generated card header.
// Provisional (unread b70265d94646, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BeardedAxe
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::pt_by(
                &Amount::Count(&permanents(Filter::AnyOf(&[
                    Filter::All(&[
                        Filter::Subtype(Subtype::Dwarf),
                        Filter::Whose(&Players::You),
                    ]),
                    Filter::All(&[
                        Filter::Subtype(Subtype::Equipment),
                        Filter::Whose(&Players::You),
                    ]),
                    Filter::All(&[
                        Filter::Subtype(Subtype::Vehicle),
                        Filter::Whose(&Players::You),
                    ]),
                ]))),
                &Amount::Count(&permanents(Filter::AnyOf(&[
                    Filter::All(&[
                        Filter::Subtype(Subtype::Dwarf),
                        Filter::Whose(&Players::You),
                    ]),
                    Filter::All(&[
                        Filter::Subtype(Subtype::Equipment),
                        Filter::Whose(&Players::You),
                    ]),
                    Filter::All(&[
                        Filter::Subtype(Subtype::Vehicle),
                        Filter::Whose(&Players::You),
                    ]),
                ]))),
                PtSigns::Plus,
            )],
        }),
        Ability::equip(mana("{2}")),
    ])
    .card();
