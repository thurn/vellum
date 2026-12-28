// Generated from the card store by `just card header`: notes go below the end marker.
//! Shield of Kaldra {4}
//! Legendary Artifact — Equipment
//!
//! Equipment named Sword of Kaldra, Shield of Kaldra, and Helm of Kaldra have indestructible.
//! Equipped creature has indestructible. (Damage and effects that say "destroy" don't destroy it.)
//! Equip {4}
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShieldOfKaldra
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Subtype(Subtype::Equipment),
                Filter::AnyOf(&[
                    Filter::Named("Sword of Kaldra"),
                    Filter::Named("Shield of Kaldra"),
                    Filter::Named("Helm of Kaldra"),
                ]),
            ])),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
        }),
        Ability::equip(mana("{4}")),
    ])
    .card();
