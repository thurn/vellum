// Generated from the card store by `just card header`: notes go below the end marker.
//! Bladed Bracers {1}
//! Artifact — Equipment
//!
//! Equipped creature gets +1/+1.
//! As long as equipped creature is a Human or an Angel, it has vigilance.
//! Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BladedBracers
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
                Filter::AnyOf(&[
                    Filter::Subtype(Subtype::Human),
                    Filter::Subtype(Subtype::Angel),
                ]),
            )),
            modifications: &[Modification::AddKeywords(Keywords::VIGILANCE)],
        }),
        Ability::equip(mana("{2}")),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();
