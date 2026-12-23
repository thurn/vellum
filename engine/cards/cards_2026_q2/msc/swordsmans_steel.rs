// Generated from the card store by `just card header`: notes go below the end marker.
//! Swordsman's Steel {4}
//! Artifact — Equipment
//!
//! When this Equipment enters, draw a card for each Equipment you control.
//! Equipped creature gets +2/+2 for each Equipment you control.
//! Equip {3}
// End of the generated card header.
// Phase draft 28e83c2613c9: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SwordsmansSteel
    .abilities(&[
        when_enters(&Effect::Draw {
            player: you(),
            count: Amount::Count(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Equipment),
                Filter::Whose(&Players::You),
            ]))),
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::pt_by(
                &Amount::Times(
                    2,
                    &Amount::Count(&permanents(Filter::All(&[
                        Filter::Subtype(Subtype::Equipment),
                        Filter::Whose(&Players::You),
                    ]))),
                ),
                &Amount::Times(
                    2,
                    &Amount::Count(&permanents(Filter::All(&[
                        Filter::Subtype(Subtype::Equipment),
                        Filter::Whose(&Players::You),
                    ]))),
                ),
                PtSigns::Plus,
            )],
        }),
        Ability::equip(mana("{3}")),
    ])
    .card();
