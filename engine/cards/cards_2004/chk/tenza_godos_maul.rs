// Generated from the card store by `just card header`: notes go below the end marker.
//! Tenza, Godo's Maul {3}
//! Legendary Artifact — Equipment
//!
//! Equipped creature gets +1/+1. As long as it's legendary, it gets an additional +2/+2. As long as
//! it's red, it has trample.
//! Equip {1} ({1}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TenzaGodosMaul
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: Some(Condition::Is(
                Objects::AttachedTo,
                Filter::Supertypes(Supertypes::LEGENDARY),
            )),
            modifications: &[Modification::ModifyPt(2, 2)],
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: Some(Condition::Is(
                Objects::AttachedTo,
                Filter::Colors(Colors::RED),
            )),
            modifications: &[Modification::AddKeywords(Keywords::TRAMPLE)],
        }),
        Ability::equip(mana("{1}")),
    ])
    .card();
