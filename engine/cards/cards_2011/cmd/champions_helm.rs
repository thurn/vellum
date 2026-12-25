// Generated from the card store by `just card header`: notes go below the end marker.
//! Champion's Helm {3}
//! Artifact — Equipment
//!
//! Equipped creature gets +2/+2.
//! As long as equipped creature is legendary, it has hexproof. (It can't be the target of spells or
//! abilities your opponents control.)
//! Equip {1}
// End of the generated card header.
// Provisional (unread 132983a5ce1b, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChampionsHelm
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(2, 2)],
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: Some(Condition::Is(
                Objects::AttachedTo,
                Filter::Supertypes(Supertypes::LEGENDARY),
            )),
            modifications: &[Modification::AddKeywords(Keywords::HEXPROOF)],
        }),
        Ability::equip(mana("{1}")),
    ])
    .card();
